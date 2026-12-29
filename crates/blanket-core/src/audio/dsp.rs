use super::{AudioError, FrameSource};
use std::collections::BTreeMap;

pub(crate) const FADE_MILLISECONDS: u32 = 30;

/// Per-frame linear ramp towards a target gain, matching the original Blanket mixer.
#[derive(Clone, Debug)]
pub(crate) struct SmoothedGain {
    gain: f32,
    target: f32,
    step_per_frame: f32,
}

impl SmoothedGain {
    pub(crate) fn new(sample_rate: u32, initial_volume: f32, fade_ms: u32) -> Self {
        let gain = initial_volume.clamp(0.0, 1.0);
        Self {
            gain,
            target: gain,
            step_per_frame: 1.0 / (sample_rate.max(1) as f32 * fade_ms.max(1) as f32 / 1000.0),
        }
    }

    pub(crate) fn set_target(&mut self, volume: f32) {
        self.target = volume.clamp(0.0, 1.0);
    }

    pub(crate) fn is_silent(&self) -> bool {
        self.gain == 0.0 && self.target == 0.0
    }

    pub(crate) fn next_gain(&mut self) -> f32 {
        if self.gain < self.target {
            self.gain = (self.gain + self.step_per_frame).min(self.target);
        } else if self.gain > self.target {
            self.gain = (self.gain - self.step_per_frame).max(self.target);
        }
        self.gain
    }

    #[cfg(test)]
    pub(crate) fn apply(&mut self, buffer: &mut [f32], channels: usize) {
        if channels == 0 {
            return;
        }
        for frame in buffer.chunks_exact_mut(channels) {
            let gain = self.next_gain();
            for sample in frame {
                *sample *= gain;
            }
        }
    }
}

struct Track {
    source: Box<dyn FrameSource>,
    source_rate: u32,
    enabled: bool,
    volume: f32,
    gain: SmoothedGain,
    current: [f32; 2],
    next: [f32; 2],
    fraction: f64,
    primed: bool,
}

impl Track {
    fn new(source: Box<dyn FrameSource>, output_rate: u32, volume: f32, enabled: bool) -> Self {
        let volume = volume.clamp(0.0, 1.0);
        let mut gain = SmoothedGain::new(output_rate, 0.0, FADE_MILLISECONDS);
        if enabled {
            gain.set_target(volume);
        }
        Self {
            source_rate: source.sample_rate(),
            source,
            enabled,
            volume,
            gain,
            current: [0.0; 2],
            next: [0.0; 2],
            fraction: 0.0,
            primed: false,
        }
    }

    fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
        if self.enabled {
            self.gain.set_target(self.volume);
        }
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        self.gain
            .set_target(if enabled { self.volume } else { 0.0 });
    }

    fn ensure_primed(&mut self) -> Result<(), AudioError> {
        if !self.primed {
            self.current = self.source.next_frame()?;
            self.next = self.source.next_frame()?;
            self.fraction = 0.0;
            self.primed = true;
        }
        Ok(())
    }

    fn render_add(&mut self, output: &mut [f32], output_rate: u32) -> Result<(), AudioError> {
        if self.gain.is_silent() {
            return Ok(());
        }
        self.ensure_primed()?;
        let step = f64::from(self.source_rate) / f64::from(output_rate.max(1));
        for frame in output.as_chunks_mut::<2>().0 {
            let fraction = self.fraction as f32;
            let left = self.current[0] + (self.next[0] - self.current[0]) * fraction;
            let right = self.current[1] + (self.next[1] - self.current[1]) * fraction;
            let gain = self.gain.next_gain();
            frame[0] += left * gain;
            frame[1] += right * gain;

            self.fraction += step;
            while self.fraction >= 1.0 {
                self.fraction -= 1.0;
                self.current = self.next;
                self.next = self.source.next_frame()?;
            }
        }
        Ok(())
    }
}

/// Mixes enabled tracks into stereo `f32` frames for the requested output sample rate.
pub(crate) struct Renderer {
    output_rate: u32,
    master: SmoothedGain,
    tracks: BTreeMap<String, Track>,
}

impl Renderer {
    pub(crate) fn new(output_rate: u32) -> Self {
        let output_rate = output_rate.max(1);
        let mut master = SmoothedGain::new(output_rate, 0.0, FADE_MILLISECONDS);
        master.set_target(0.7);
        Self {
            output_rate,
            master,
            tracks: BTreeMap::new(),
        }
    }

    pub(crate) fn set_output_rate(&mut self, output_rate: u32) {
        let output_rate = output_rate.max(1);
        if output_rate != self.output_rate {
            let master_target = self.master.target;
            self.output_rate = output_rate;
            let mut master = SmoothedGain::new(output_rate, 0.0, FADE_MILLISECONDS);
            master.set_target(master_target);
            self.master = master;
            for track in self.tracks.values_mut() {
                let gain = SmoothedGain::new(
                    output_rate,
                    if track.enabled { track.volume } else { 0.0 },
                    FADE_MILLISECONDS,
                );
                track.gain = gain;
            }
        }
    }

    pub(crate) fn set_master_volume(&mut self, volume: f32) {
        self.master.set_target(volume);
    }

    pub(crate) fn has_track(&self, id: &str) -> bool {
        self.tracks.contains_key(id)
    }

    pub(crate) fn add_track(
        &mut self,
        id: &str,
        source: Box<dyn FrameSource>,
        volume: f32,
        enabled: bool,
    ) {
        self.tracks.insert(
            id.to_owned(),
            Track::new(source, self.output_rate, volume, enabled),
        );
    }

    pub(crate) fn set_track_volume(&mut self, id: &str, volume: f32) {
        if let Some(track) = self.tracks.get_mut(id) {
            track.set_volume(volume);
        }
    }

    pub(crate) fn set_track_enabled(&mut self, id: &str, enabled: bool) {
        if let Some(track) = self.tracks.get_mut(id) {
            track.set_enabled(enabled);
        }
    }

    pub(crate) fn has_enabled_track(&self) -> bool {
        self.tracks.values().any(|track| track.enabled)
    }

    pub(crate) fn render(&mut self, output: &mut [f32]) -> Result<(), AudioError> {
        output.fill(0.0);
        let output_rate = self.output_rate;
        for track in self.tracks.values_mut() {
            if !track.gain.is_silent() {
                track.render_add(output, output_rate)?;
            }
        }
        for frame in output.as_chunks_mut::<2>().0 {
            let gain = self.master.next_gain();
            frame[0] = (frame[0] * gain).clamp(-1.0, 1.0);
            frame[1] = (frame[1] * gain).clamp(-1.0, 1.0);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    struct ConstantSource {
        rate: u32,
        value: [f32; 2],
        read_count: Arc<AtomicUsize>,
    }

    impl ConstantSource {
        fn new(rate: u32, value: f32) -> Self {
            Self {
                rate,
                value: [value, value],
                read_count: Arc::new(AtomicUsize::new(0)),
            }
        }
    }

    impl FrameSource for ConstantSource {
        fn sample_rate(&self) -> u32 {
            self.rate
        }

        fn next_frame(&mut self) -> Result<[f32; 2], AudioError> {
            self.read_count.fetch_add(1, Ordering::SeqCst);
            Ok(self.value)
        }
    }

    #[test]
    fn smoothed_gain_ramps_by_one_step_per_frame() {
        let mut gain = SmoothedGain::new(1000, 0.0, 10);
        gain.set_target(1.0);
        let mut buffer = vec![1.0; 20];
        gain.apply(&mut buffer, 1);
        assert!((buffer[0] - 0.1).abs() < 1e-6);
        assert!((buffer[9] - 1.0).abs() < 1e-6);
        assert!((buffer[19] - 1.0).abs() < 1e-6);

        gain.set_target(0.0);
        let mut buffer = vec![1.0; 20];
        gain.apply(&mut buffer, 1);
        assert!((buffer[0] - 0.9).abs() < 1e-6);
        assert!((buffer[19] - 0.0).abs() < 1e-6);
    }

    #[test]
    fn silent_track_does_not_read_the_source() {
        let source = ConstantSource::new(1000, 1.0);
        let reads = Arc::clone(&source.read_count);
        let mut track = Track::new(Box::new(source), 1000, 0.0, false);
        let mut output = vec![0.0; 20];
        track.render_add(&mut output, 1000).unwrap();
        assert!(output.iter().all(|sample| *sample == 0.0));
        assert_eq!(reads.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn zero_master_volume_stays_silent_from_first_frame() {
        let mut renderer = Renderer::new(1000);
        renderer.add_track("loud", Box::new(ConstantSource::new(1000, 1.0)), 1.0, true);
        renderer.set_master_volume(0.0);
        let mut output = vec![0.0; 2000];
        renderer.render(&mut output).unwrap();
        assert!(output.iter().all(|sample| *sample == 0.0));
    }

    #[test]
    fn resampling_keeps_constant_signal() {
        let source = ConstantSource::new(22050, 0.5);
        let mut track = Track::new(Box::new(source), 44100, 1.0, true);
        // Let the fade-in finish by rendering enough frames.
        let mut output = vec![0.0; 4410];
        track.render_add(&mut output, 44100).unwrap();
        assert!(output[0] < 0.01);
        assert!((output[4409] - 0.5).abs() < 0.01);
    }

    struct SequenceSource {
        rate: u32,
        frames: Vec<[f32; 2]>,
        index: usize,
    }

    impl FrameSource for SequenceSource {
        fn sample_rate(&self) -> u32 {
            self.rate
        }

        fn next_frame(&mut self) -> Result<[f32; 2], AudioError> {
            let frame = self.frames[self.index.min(self.frames.len() - 1)];
            self.index += 1;
            Ok(frame)
        }
    }

    #[test]
    fn resampling_interpolates_stereo_channels_independently() {
        let source = SequenceSource {
            rate: 2,
            frames: vec![[0.0, 1.0], [1.0, 0.0], [2.0, -1.0]],
            index: 0,
        };
        let mut track = Track::new(Box::new(source), 4, 1.0, true);
        let mut output = vec![0.0; 8];
        track.render_add(&mut output, 4).unwrap();
        let expected = [[0.0, 1.0], [0.5, 0.5], [1.0, 0.0], [1.5, -0.5]];
        for (actual, expected) in output.as_chunks::<2>().0.iter().zip(expected) {
            assert!(
                (actual[0] - expected[0]).abs() < 1e-6,
                "left was {actual:?}"
            );
            assert!(
                (actual[1] - expected[1]).abs() < 1e-6,
                "right was {actual:?}"
            );
        }
    }

    #[test]
    fn renderer_mixes_master_volume() {
        let mut renderer = Renderer::new(1000);
        renderer.set_master_volume(0.5);
        renderer.add_track("a", Box::new(ConstantSource::new(1000, 0.5)), 1.0, true);
        renderer.add_track("b", Box::new(ConstantSource::new(1000, 0.25)), 1.0, true);
        // Master starts at 0.7 and smooths to 0.5; verify the eventual sum.
        let mut output = vec![0.0; 2004];
        renderer.render(&mut output).unwrap();
        let last = output[output.len() - 1];
        assert!((last - 0.375).abs() < 0.01, "last sample was {last}");
    }
}
