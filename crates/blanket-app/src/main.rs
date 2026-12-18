#![windows_subsystem = "windows"]

mod app;
mod assets;
mod window;

use app::BlanketApp;
use windows_reactor::App;

fn main() {
    App::run_application::<BlanketApp>(()).expect("Blanket failed to start");
}
