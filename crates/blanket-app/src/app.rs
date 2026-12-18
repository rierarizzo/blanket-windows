use crate::assets::{EmbeddedSounds, ensure_icon_file};
use crate::window::{MainWindow, MainWindowInput};
use blanket_core::audio::WasapiAudioService;
use blanket_core::controller::{AppSnapshot, SharedController};
use blanket_core::state::default_state_path;
use blanket_core::{AppController, BUILT_IN_SOUNDS, JsonStateStore};
use std::sync::Arc;
use windows_reactor::*;

#[derive(Clone)]
pub enum AppMessage {
    WindowSnapshot(AppSnapshot),
    WindowClosed,
    TrayActivate,
    TrayMenu(Key),
}

pub struct BlanketApp {
    controller: SharedController,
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
        let audio = Arc::new(
            WasapiAudioService::new(BUILT_IN_SOUNDS.iter().copied(), Arc::new(EmbeddedSounds))
                .expect("Could not initialize the audio service"),
        );
        let store = Box::new(JsonStateStore::new(default_state_path()));
        let controller = SharedController::new(AppController::new(BUILT_IN_SOUNDS, audio, store));
        let snapshot = controller.borrow().snapshot();
        let on_snapshot = context.callback(AppMessage::WindowSnapshot);
        let on_closed = context.callback(|()| AppMessage::WindowClosed);
        context.show_window("main");
        Self {
            controller,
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
                self.controller.borrow().save();
                if !self.controller.borrow().snapshot().is_playing {
                    self.tray_visible = false;
                }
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
                    self.controller.borrow().save();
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
