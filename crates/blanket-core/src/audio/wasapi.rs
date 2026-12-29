use super::dsp::Renderer;
use super::vorbis::VorbisSource;
use super::{AudioError, AudioEvent, AudioEventHandler, AudioService, FrameSource, SoundSource};
use crate::models::SoundDefinition;
use std::collections::HashMap;
use std::ffi::c_void;
use std::ptr;
use std::slice;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_FAILED, WAIT_OBJECT_0};
use windows::Win32::Media::Audio::{
    AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_EVENTCALLBACK, IAudioClient, IAudioRenderClient,
    IMMDeviceEnumerator, MMDeviceEnumerator, WAVEFORMATEXTENSIBLE, eConsole, eRender,
};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
    CoUninitialize,
};
use windows::Win32::System::Threading::{
    CreateEventW, SetEvent, WaitForMultipleObjects, WaitForSingleObject,
};
use windows_core::GUID;

const WAVE_FORMAT_PCM: u16 = 1;
const WAVE_FORMAT_IEEE_FLOAT: u16 = 3;
const WAVE_FORMAT_EXTENSIBLE: u16 = 0xFFFE;
const KSDATAFORMAT_SUBTYPE_IEEE_FLOAT: GUID =
    GUID::from_u128(0x00000003_0000_0010_8000_00aa00389b71);
const KSDATAFORMAT_SUBTYPE_PCM: GUID = GUID::from_u128(0x00000001_0000_0010_8000_00aa00389b71);
const BUFFER_DURATION_100NS: i64 = 500_000; // 50 ms
const INFINITE: u32 = 0xFFFF_FFFF;

struct EventHandle(HANDLE);

// Kernel event handles are process-wide and safe to share across threads.
unsafe impl Send for EventHandle {}
unsafe impl Sync for EventHandle {}

impl EventHandle {
    fn new() -> Result<Self, AudioError> {
        let handle = unsafe { CreateEventW(None, false, false, None) }.map_err(|error| {
            AudioError::Device(format!("could not create audio event: {error}"))
        })?;
        Ok(Self(handle))
    }

    fn signal(&self) {
        unsafe {
            let _ = SetEvent(self.0);
        }
    }

    fn raw(&self) -> HANDLE {
        self.0
    }
}

impl Drop for EventHandle {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

struct Control {
    playing: AtomicBool,
    shutdown: AtomicBool,
}

struct EngineState {
    renderer: Renderer,
    volumes: HashMap<String, f32>,
}

impl EngineState {
    fn new(output_rate: u32) -> Self {
        Self {
            renderer: Renderer::new(output_rate),
            volumes: HashMap::new(),
        }
    }

    fn volume(&self, id: &str) -> f32 {
        self.volumes.get(id).copied().unwrap_or(0.5)
    }
}

pub struct WasapiAudioService {
    state: Arc<Mutex<EngineState>>,
    definitions: HashMap<String, SoundDefinition>,
    source: Arc<dyn SoundSource>,
    handler: Arc<Mutex<Option<AudioEventHandler>>>,
    control: Arc<Control>,
    wake: Arc<EventHandle>,
    worker: Mutex<Option<Worker>>,
}

struct Worker {
    thread: Option<JoinHandle<()>>,
    failed: Arc<AtomicBool>,
}

impl Worker {
    fn shutdown(&mut self) {
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.shutdown();
    }
}

impl WasapiAudioService {
    pub fn new(
        definitions: impl IntoIterator<Item = SoundDefinition>,
        source: Arc<dyn SoundSource>,
    ) -> Result<Self, AudioError> {
        let definitions: HashMap<String, SoundDefinition> = definitions
            .into_iter()
            .map(|definition| (definition.id.to_owned(), definition))
            .collect();
        let mut state = EngineState::new(44_100);
        for id in definitions.keys() {
            state.volumes.insert(id.clone(), 0.5);
        }
        Ok(Self {
            state: Arc::new(Mutex::new(state)),
            definitions,
            source,
            handler: Arc::new(Mutex::new(None)),
            control: Arc::new(Control {
                playing: AtomicBool::new(false),
                shutdown: AtomicBool::new(false),
            }),
            wake: Arc::new(EventHandle::new()?),
            worker: Mutex::new(None),
        })
    }

    fn lock_state(&self) -> std::sync::MutexGuard<'_, EngineState> {
        self.state.lock().unwrap_or_else(|error| error.into_inner())
    }

    fn ensure_track_loaded(
        &self,
        id: &str,
        definition: &SoundDefinition,
    ) -> Result<(), AudioError> {
        if self.lock_state().renderer.has_track(id) {
            return Ok(());
        }
        let data = self.source.load(definition)?;
        let source = VorbisSource::open(data)?;
        let mut state = self.lock_state();
        if !state.renderer.has_track(id) {
            let volume = state.volume(id);
            state
                .renderer
                .add_track(id, Box::new(source) as Box<dyn FrameSource>, volume, false);
        }
        Ok(())
    }

    fn ensure_worker(&self) -> Result<(), AudioError> {
        let mut worker = self
            .worker
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let healthy = worker
            .as_ref()
            .is_some_and(|current| !current.failed.load(Ordering::Acquire));
        if healthy {
            return Ok(());
        }
        if let Some(mut stale) = worker.take() {
            stale.shutdown();
        }

        self.control.shutdown.store(false, Ordering::Release);
        self.control.playing.store(true, Ordering::Release);
        let failed = Arc::new(AtomicBool::new(false));
        let failed_thread = Arc::clone(&failed);
        let control = Arc::clone(&self.control);
        let wake = Arc::clone(&self.wake);
        let state = Arc::clone(&self.state);
        let handler = Arc::clone(&self.handler);
        let (ready_tx, ready_rx) = mpsc::sync_channel::<Result<(), AudioError>>(1);

        let thread = thread::Builder::new()
            .name("blanket-audio".to_owned())
            .spawn(move || {
                audio_thread_main(state, control, wake, failed_thread, handler, ready_tx);
            })
            .map_err(|error| {
                AudioError::Device(format!("could not start the audio thread: {error}"))
            })?;

        match ready_rx.recv() {
            Ok(Ok(())) => {
                *worker = Some(Worker {
                    thread: Some(thread),
                    failed,
                });
                Ok(())
            }
            Ok(Err(error)) => {
                let _ = thread.join();
                self.control.playing.store(false, Ordering::Release);
                Err(error)
            }
            Err(_) => {
                let _ = thread.join();
                self.control.playing.store(false, Ordering::Release);
                Err(AudioError::Device(
                    "the audio thread stopped before playback started".to_owned(),
                ))
            }
        }
    }
}

impl AudioService for WasapiAudioService {
    fn set_event_handler(&self, handler: Option<AudioEventHandler>) {
        *self
            .handler
            .lock()
            .unwrap_or_else(|error| error.into_inner()) = handler;
    }

    fn set_master_volume(&self, volume: f32) {
        self.lock_state().renderer.set_master_volume(volume);
    }

    fn set_sound_volume(&self, sound_id: &str, volume: f32) {
        if !self.definitions.contains_key(sound_id) {
            return;
        }
        let volume = volume.clamp(0.0, 1.0);
        let mut state = self.lock_state();
        state.volumes.insert(sound_id.to_owned(), volume);
        state.renderer.set_track_volume(sound_id, volume);
    }

    fn set_sound_enabled(&self, sound_id: &str, enabled: bool) -> Result<(), AudioError> {
        let definition = self
            .definitions
            .get(sound_id)
            .cloned()
            .ok_or_else(|| AudioError::Source(format!("unknown sound '{sound_id}'")))?;
        if !enabled {
            self.lock_state()
                .renderer
                .set_track_enabled(sound_id, false);
            return Ok(());
        }
        self.ensure_track_loaded(sound_id, &definition)?;
        self.lock_state().renderer.set_track_enabled(sound_id, true);
        Ok(())
    }

    fn play(&self) -> Result<(), AudioError> {
        if !self.lock_state().renderer.has_enabled_track() {
            return Ok(());
        }
        self.ensure_worker()?;
        self.control.playing.store(true, Ordering::Release);
        self.wake.signal();
        Ok(())
    }

    fn pause(&self) {
        self.control.playing.store(false, Ordering::Release);
        self.wake.signal();
    }
}

impl Drop for WasapiAudioService {
    fn drop(&mut self) {
        self.control.shutdown.store(true, Ordering::Release);
        self.control.playing.store(false, Ordering::Release);
        self.wake.signal();
        let mut worker = self
            .worker
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        if let Some(mut current) = worker.take() {
            current.shutdown();
        }
    }
}

fn audio_thread_main(
    state: Arc<Mutex<EngineState>>,
    control: Arc<Control>,
    wake: Arc<EventHandle>,
    failed: Arc<AtomicBool>,
    handler: Arc<Mutex<Option<AudioEventHandler>>>,
    ready: mpsc::SyncSender<Result<(), AudioError>>,
) {
    let session = match AudioSession::new() {
        Ok(session) => session,
        Err(error) => {
            let _ = ready.send(Err(error));
            return;
        }
    };
    if let Ok(mut engine) = state.lock() {
        engine.renderer.set_output_rate(session.sample_rate);
    }
    if ready.send(Ok(())).is_err() {
        return;
    }
    let result = run_session(&session, &state, &control, &wake);
    if let Err(error) = result
        && !control.shutdown.load(Ordering::Acquire)
    {
        control.playing.store(false, Ordering::Release);
        failed.store(true, Ordering::Release);
        let handler = handler.lock().unwrap_or_else(|e| e.into_inner()).clone();
        if let Some(handler) = handler {
            handler(AudioEvent::Stopped(Some(error.to_string())));
        }
    }
}

struct ComGuard;

impl Drop for ComGuard {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}

#[derive(Clone, Copy)]
enum SampleFormat {
    Float32,
    Int16,
}

struct AudioSession {
    client: IAudioClient,
    render_client: IAudioRenderClient,
    audio_event: EventHandle,
    buffer_frames: u32,
    sample_rate: u32,
    channels: usize,
    sample_format: SampleFormat,
    _com: ComGuard,
}

impl AudioSession {
    fn new() -> Result<Self, AudioError> {
        let coinit = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        coinit
            .ok()
            .map_err(|error| AudioError::Device(format!("COM initialization failed: {error}")))?;
        let com = ComGuard;

        unsafe {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).map_err(|error| {
                    AudioError::Device(format!("audio endpoint enumeration failed: {error}"))
                })?;
            let device = enumerator
                .GetDefaultAudioEndpoint(eRender, eConsole)
                .map_err(|error| {
                    AudioError::Device(format!("no audio output device is available: {error}"))
                })?;
            let client: IAudioClient = device.Activate(CLSCTX_ALL, None).map_err(|error| {
                AudioError::Device(format!("could not activate audio output: {error}"))
            })?;
            let mix_ptr = client.GetMixFormat().map_err(|error| {
                AudioError::Device(format!("could not query the audio format: {error}"))
            })?;

            let base = ptr::read_unaligned(mix_ptr);
            let channels = usize::from(base.nChannels);
            let sample_rate = base.nSamplesPerSec;
            let bits = base.wBitsPerSample;
            let mut tag = base.wFormatTag;
            let mut subformat = None;
            if tag == WAVE_FORMAT_EXTENSIBLE && base.cbSize >= 22 {
                let extended = ptr::read_unaligned(mix_ptr as *const WAVEFORMATEXTENSIBLE);
                subformat = Some(extended.SubFormat);
            }
            if tag == WAVE_FORMAT_EXTENSIBLE {
                tag = if subformat == Some(KSDATAFORMAT_SUBTYPE_IEEE_FLOAT) {
                    WAVE_FORMAT_IEEE_FLOAT
                } else if subformat == Some(KSDATAFORMAT_SUBTYPE_PCM) {
                    WAVE_FORMAT_PCM
                } else {
                    0
                };
            }
            let sample_format = match (tag, bits) {
                (WAVE_FORMAT_IEEE_FLOAT, 32) => SampleFormat::Float32,
                (WAVE_FORMAT_PCM, 16) => SampleFormat::Int16,
                _ => {
                    CoTaskMemFree(Some(mix_ptr.cast::<c_void>()));
                    return Err(AudioError::Device(
                        "the audio output format is not supported".to_owned(),
                    ));
                }
            };
            if channels == 0 || sample_rate == 0 {
                CoTaskMemFree(Some(mix_ptr.cast::<c_void>()));
                return Err(AudioError::Device(
                    "the audio output has an invalid format".to_owned(),
                ));
            }

            let init_result = client.Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                AUDCLNT_STREAMFLAGS_EVENTCALLBACK,
                BUFFER_DURATION_100NS,
                0,
                mix_ptr,
                None,
            );
            CoTaskMemFree(Some(mix_ptr.cast::<c_void>()));
            init_result.map_err(|error| {
                AudioError::Device(format!("could not initialize audio output: {error}"))
            })?;

            let audio_event = EventHandle::new()?;
            client.SetEventHandle(audio_event.raw()).map_err(|error| {
                AudioError::Device(format!("could not attach the audio event: {error}"))
            })?;
            let buffer_frames = client.GetBufferSize().map_err(|error| {
                AudioError::Device(format!("could not query the audio buffer size: {error}"))
            })?;
            let render_client: IAudioRenderClient = client.GetService().map_err(|error| {
                AudioError::Device(format!("could not access audio rendering: {error}"))
            })?;

            Ok(Self {
                client,
                render_client,
                audio_event,
                buffer_frames,
                sample_rate,
                channels,
                sample_format,
                _com: com,
            })
        }
    }
}

fn device_error(error: windows_core::Error) -> AudioError {
    AudioError::Device(format!("audio output failed: {error}"))
}

fn run_session(
    session: &AudioSession,
    state: &Arc<Mutex<EngineState>>,
    control: &Control,
    wake: &EventHandle,
) -> Result<(), AudioError> {
    let mut scratch = Vec::<f32>::new();
    let mut started = false;
    loop {
        if control.shutdown.load(Ordering::Acquire) {
            break;
        }
        if !control.playing.load(Ordering::Acquire) {
            if started {
                unsafe {
                    let _ = session.client.Stop();
                    let _ = session.client.Reset();
                }
                started = false;
            }
            unsafe {
                WaitForSingleObject(wake.raw(), INFINITE);
            }
            continue;
        }
        if !started {
            let padding = unsafe { session.client.GetCurrentPadding() }.map_err(device_error)?;
            let available = session.buffer_frames.saturating_sub(padding);
            if available > 0 {
                fill_buffer(session, state, &mut scratch, available)?;
            }
            unsafe { session.client.Start() }.map_err(device_error)?;
            started = true;
            continue;
        }

        let padding = unsafe { session.client.GetCurrentPadding() }.map_err(device_error)?;
        let available = session.buffer_frames.saturating_sub(padding);
        if available > 0 {
            fill_buffer(session, state, &mut scratch, available)?;
        } else {
            let handles = [session.audio_event.raw(), wake.raw()];
            let wait = unsafe { WaitForMultipleObjects(&handles, false, INFINITE) };
            if wait == WAIT_FAILED {
                return Err(AudioError::Device(
                    "waiting for the audio device failed".to_owned(),
                ));
            }
            // WAIT_OBJECT_0 (audio ready) and WAIT_OBJECT_0 + 1 (control change) both loop.
            if wait.0 != WAIT_OBJECT_0.0 && wait.0 != WAIT_OBJECT_0.0 + 1 {
                return Err(AudioError::Device(
                    "the audio device wait was abandoned".to_owned(),
                ));
            }
        }
    }
    if started {
        unsafe {
            let _ = session.client.Stop();
            let _ = session.client.Reset();
        }
    }
    Ok(())
}

fn fill_buffer(
    session: &AudioSession,
    state: &Arc<Mutex<EngineState>>,
    scratch: &mut Vec<f32>,
    frames: u32,
) -> Result<(), AudioError> {
    let stereo_samples = frames as usize * 2;
    scratch.resize(stereo_samples, 0.0);
    {
        let mut engine = state.lock().unwrap_or_else(|error| error.into_inner());
        engine.renderer.render(&mut scratch[..stereo_samples])?;
    }

    let destination = unsafe { session.render_client.GetBuffer(frames) }.map_err(device_error)?;
    let total_samples = frames as usize * session.channels;
    match session.sample_format {
        SampleFormat::Float32 => {
            let output =
                unsafe { slice::from_raw_parts_mut(destination.cast::<f32>(), total_samples) };
            write_f32(output, &scratch[..stereo_samples], session.channels);
        }
        SampleFormat::Int16 => {
            let output =
                unsafe { slice::from_raw_parts_mut(destination.cast::<i16>(), total_samples) };
            write_i16(output, &scratch[..stereo_samples], session.channels);
        }
    }
    unsafe { session.render_client.ReleaseBuffer(frames, 0) }.map_err(device_error)?;
    Ok(())
}

fn write_f32(destination: &mut [f32], stereo: &[f32], channels: usize) {
    match channels {
        1 => {
            for (frame, out) in stereo.as_chunks::<2>().0.iter().zip(destination.iter_mut()) {
                *out = (frame[0] + frame[1]) * 0.5;
            }
        }
        2 => destination.copy_from_slice(stereo),
        _ => {
            destination.fill(0.0);
            for (frame, out) in stereo
                .as_chunks::<2>()
                .0
                .iter()
                .zip(destination.chunks_exact_mut(channels))
            {
                out[0] = frame[0];
                out[1] = frame[1];
            }
        }
    }
}

fn write_i16(destination: &mut [i16], stereo: &[f32], channels: usize) {
    let convert = |sample: f32| (sample.clamp(-1.0, 1.0) * 32_767.0).round() as i16;
    match channels {
        1 => {
            for (frame, out) in stereo.as_chunks::<2>().0.iter().zip(destination.iter_mut()) {
                *out = convert((frame[0] + frame[1]) * 0.5);
            }
        }
        2 => {
            for (frame, out) in stereo
                .as_chunks::<2>()
                .0
                .iter()
                .zip(destination.as_chunks_mut::<2>().0.iter_mut())
            {
                out[0] = convert(frame[0]);
                out[1] = convert(frame[1]);
            }
        }
        _ => {
            destination.fill(0);
            for (frame, out) in stereo
                .as_chunks::<2>()
                .0
                .iter()
                .zip(destination.chunks_exact_mut(channels))
            {
                out[0] = convert(frame[0]);
                out[1] = convert(frame[1]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{write_f32, write_i16};

    #[test]
    fn write_f32_handles_mono_stereo_and_multichannel() {
        let stereo = [0.25, -0.5, 0.75, 1.0];
        let mut out = [0.0; 4];
        write_f32(&mut out, &stereo, 2);
        assert_eq!(out, stereo);

        let mut mono = [0.0; 2];
        write_f32(&mut mono, &[1.0, 0.0, -0.5, -0.25], 1);
        assert_eq!(mono, [0.5, -0.375]);

        let mut multichannel = [0.0; 6];
        write_f32(&mut multichannel, &stereo, 3);
        assert_eq!(multichannel, [0.25, -0.5, 0.0, 0.75, 1.0, 0.0]);
    }

    #[test]
    fn write_i16_clamps_and_handles_channels() {
        let mut stereo = [0_i16; 4];
        write_i16(&mut stereo, &[1.5, -1.5, 0.25, -0.5], 2);
        assert_eq!(stereo, [32767, -32767, 8192, -16384]);

        let mut mono = [0_i16; 2];
        write_i16(&mut mono, &[0.25, 0.75, -0.25, -0.75], 1);
        assert_eq!(mono, [16384, -16384]);

        let mut multichannel = [0_i16; 6];
        write_i16(&mut multichannel, &[1.5, -1.5, 0.25, 0.5], 3);
        assert_eq!(multichannel, [32767, -32767, 0, 8192, 16384, 0]);
    }
}
