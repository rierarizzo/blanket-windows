use crate::assets::{EmbeddedSounds, ensure_icon_file};
use crate::window::{MainWindow, MainWindowInput};
use blanket_core::audio::{AudioEvent, AudioService, WasapiAudioService};
use blanket_core::controller::{AppSnapshot, SharedController};
use blanket_core::state::default_state_path;
use blanket_core::{AppController, BUILT_IN_SOUNDS, JsonStateStore};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::ffi::c_void;
use std::sync::{Arc, Mutex};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, HWND_MESSAGE, PostMessageW, RegisterClassW,
    UnregisterClassW, WINDOW_EX_STYLE, WINDOW_STYLE, WNDCLASSW,
};
use windows::core::{Error, PCWSTR};
use windows_reactor::*;

const WM_APP_AUDIO_EVENT: u32 = 0x8000;

thread_local! {
    static AUDIO_EVENT_SINK: RefCell<Option<Callback<AudioEvent>>> = RefCell::new(None);
}

static PENDING_AUDIO_EVENTS: Mutex<VecDeque<AudioEvent>> = Mutex::new(VecDeque::new());

unsafe extern "system" fn audio_event_window_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_APP_AUDIO_EVENT {
        let events: Vec<AudioEvent> = PENDING_AUDIO_EVENTS
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .drain(..)
            .collect();
        AUDIO_EVENT_SINK.with(|sink| {
            let sink = sink.borrow().clone();
            if let Some(sink) = sink {
                for event in events {
                    sink.call(event);
                }
            }
        });
        return LRESULT(0);
    }
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

struct AudioEventWindow {
    hwnd: HWND,
    class_name: PCWSTR,
    instance: HINSTANCE,
}

impl AudioEventWindow {
    fn new() -> windows::core::Result<Self> {
        let class_name = windows::core::w!("Blanket.AudioEvents");
        let instance = HINSTANCE::from(unsafe { GetModuleHandleW(None)? });
        let window_class = WNDCLASSW {
            style: Default::default(),
            lpfnWndProc: Some(audio_event_window_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            hIcon: Default::default(),
            hCursor: Default::default(),
            hbrBackground: Default::default(),
            lpszMenuName: PCWSTR::null(),
            lpszClassName: class_name,
        };
        if unsafe { RegisterClassW(&window_class) } == 0 {
            return Err(Error::from_thread());
        }
        let hwnd = match unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                class_name,
                windows::core::w!("Blanket audio events"),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                Some(HWND_MESSAGE),
                None,
                Some(instance),
                None,
            )
        } {
            Ok(hwnd) => hwnd,
            Err(error) => {
                unsafe {
                    let _ = UnregisterClassW(class_name, Some(instance));
                }
                return Err(error);
            }
        };
        Ok(Self {
            hwnd,
            class_name,
            instance,
        })
    }

    fn raw(&self) -> isize {
        self.hwnd.0 as isize
    }
}

impl Drop for AudioEventWindow {
    fn drop(&mut self) {
        PENDING_AUDIO_EVENTS
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .clear();
        unsafe {
            let _ = DestroyWindow(self.hwnd);
            let _ = UnregisterClassW(self.class_name, Some(self.instance));
        }
    }
}

fn audio_event_handler(
    context: &ApplicationContext<BlanketApp>,
    window: &AudioEventWindow,
) -> Arc<dyn Fn(AudioEvent) + Send + Sync> {
    AUDIO_EVENT_SINK.with(|sink| {
        *sink.borrow_mut() = Some(context.callback(AppMessage::AudioEvent));
    });
    let hwnd = window.raw();
    Arc::new(move |event| {
        PENDING_AUDIO_EVENTS
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .push_back(event);
        let hwnd = HWND(hwnd as *mut c_void);
        unsafe {
            let _ = PostMessageW(Some(hwnd), WM_APP_AUDIO_EVENT, WPARAM(0), LPARAM(0));
        }
    })
}

#[derive(Clone)]
pub enum AppMessage {
    WindowSnapshot(AppSnapshot),
    WindowClosed,
    TrayActivate,
    TrayMenu(Key),
    AudioEvent(AudioEvent),
}

pub struct BlanketApp {
    controller: SharedController,
    _audio_events: AudioEventWindow,
    snapshot: AppSnapshot,
    icon_path: String,
    tray_visible: bool,
    on_snapshot: Callback<AppSnapshot>,
    on_closed: Callback<()>,
}

impl Application for BlanketApp {
    type Input = ();
    type Message = AppMessage;

    fn create(_: &(), context: &ApplicationContext<Self>) -> Self {
        let audio_events =
            AudioEventWindow::new().expect("Could not create the audio event window");
        let audio = Arc::new(
            WasapiAudioService::new(BUILT_IN_SOUNDS.iter().copied(), Arc::new(EmbeddedSounds))
                .expect("Could not initialize the audio service"),
        );
        audio.set_event_handler(Some(audio_event_handler(context, &audio_events)));
        let store = Box::new(JsonStateStore::new(default_state_path()));
        let controller = SharedController::new(AppController::new(BUILT_IN_SOUNDS, audio, store));
        let snapshot = controller.borrow().snapshot();
        let on_snapshot = context.callback(AppMessage::WindowSnapshot);
        let on_closed = context.callback(|()| AppMessage::WindowClosed);
        context.show_window("main");
        Self {
            controller,
            _audio_events: audio_events,
            snapshot,
            icon_path: ensure_icon_file().to_string_lossy().into_owned(),
            tray_visible: true,
            on_snapshot,
            on_closed,
        }
    }

    fn update(&mut self, message: AppMessage, context: &ApplicationContext<Self>) {
        match message {
            AppMessage::WindowSnapshot(snapshot) => {
                self.snapshot = snapshot;
            }
            AppMessage::WindowClosed => {
                let mut controller = self.controller.borrow_mut();
                controller.save();
                if !controller.snapshot().is_playing {
                    self.tray_visible = false;
                }
            }
            AppMessage::AudioEvent(event) => {
                self.controller.borrow_mut().on_audio_event(event);
                self.snapshot = self.controller.borrow().snapshot();
            }
            AppMessage::TrayActivate => {
                context.show_window("main");
            }
            AppMessage::TrayMenu(key) => match key.as_str() {
                Some("open") => context.show_window("main"),
                Some("play") => {
                    self.controller.borrow_mut().play();
                    self.snapshot = self.controller.borrow().snapshot();
                }
                Some("pause") => {
                    self.controller.borrow_mut().pause();
                    self.snapshot = self.controller.borrow().snapshot();
                }
                Some("close") => {
                    self.controller.borrow_mut().save();
                    context.exit();
                }
                _ => {}
            },
        }
    }

    fn view(&self, _: &(), context: &ApplicationViewContext<Self>) -> ApplicationView {
        let view = ApplicationView::new().window::<MainWindow>(
            "main",
            MainWindowInput {
                controller: self.controller.clone(),
                snapshot: self.snapshot.clone(),
                sync_snapshot: self.on_snapshot.clone(),
                closed: self.on_closed.clone(),
                icon_path: self.icon_path.clone(),
            },
        );
        if !self.tray_visible {
            return view;
        }

        let can_play = self.snapshot.has_active_sounds && !self.snapshot.is_playing;
        let can_pause = self.snapshot.has_active_sounds && self.snapshot.is_playing;
        let menu_item = |enabled: bool, key: &str, label: &str| {
            if enabled {
                MenuItem::item(key, label)
            } else {
                MenuItem::disabled(key, label)
            }
        };
        let menu = Menu::new(
            [
                menu_item(can_play, "play", "Play"),
                menu_item(can_pause, "pause", "Pause"),
                MenuItem::separator("separator"),
                MenuItem::item("close", "Close"),
            ],
            context.callback(AppMessage::TrayMenu),
        );
        view.notify_icon(
            "tray",
            NotifyIcon::new(&self.icon_path)
                .tooltip("Blanket")
                .on_activate(context.callback(|_| AppMessage::TrayActivate))
                .menu(menu),
        )
    }
}

impl Drop for BlanketApp {
    fn drop(&mut self) {
        self.controller.borrow().audio().set_event_handler(None);
        AUDIO_EVENT_SINK.with(|sink| {
            sink.borrow_mut().take();
        });
    }
}
