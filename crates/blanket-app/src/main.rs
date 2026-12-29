#![windows_subsystem = "windows"]

mod app;
mod assets;
mod window;

use app::BlanketApp;
use windows::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, ERROR_SUCCESS, GetLastError, HANDLE, SetLastError,
};
use windows::Win32::System::Threading::CreateMutexW;
use windows::core::PCWSTR;
use windows_reactor::App;

struct SingleInstance(HANDLE);

impl Drop for SingleInstance {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

fn acquire_single_instance(name: PCWSTR) -> windows::core::Result<Option<SingleInstance>> {
    unsafe {
        SetLastError(ERROR_SUCCESS);
        let handle = CreateMutexW(None, false, name)?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let _ = CloseHandle(handle);
            Ok(None)
        } else {
            Ok(Some(SingleInstance(handle)))
        }
    }
}

fn main() {
    let Some(_instance) =
        acquire_single_instance(windows::core::w!("Local\\Blanket.SingleInstance"))
            .expect("Could not acquire the single-instance mutex")
    else {
        return;
    };
    App::run_application::<BlanketApp>(()).expect("Blanket failed to start");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn second_instance_exits_while_first_is_alive() {
        let name = windows::core::w!("Local\\Blanket.Tests.SingleInstance");
        let first = acquire_single_instance(name)
            .expect("create first mutex")
            .expect("first instance");
        assert!(
            acquire_single_instance(name)
                .expect("create second mutex")
                .is_none()
        );
        drop(first);
        assert!(
            acquire_single_instance(name)
                .expect("create third mutex")
                .is_some()
        );
    }
}
