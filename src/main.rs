#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(any(windows, test))]
mod discover;
#[cfg(windows)]
mod native;
#[cfg(any(windows, test))]
mod policy;
#[cfg(windows)]
fn main() {
    use windows::{
        core::{w, HSTRING},
        Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK},
    };
    if let Err(e) = native::run() {
        let message=HSTRING::from(format!("Не удалось запустить LaxSearch.\n\n{e}\n\nПроверьте, установлен ли актуальный Microsoft Edge WebView2 Runtime и находится ли папка ui рядом с программой."));
        unsafe {
            MessageBoxW(None, &message, w!("LaxSearch"), MB_OK | MB_ICONERROR);
        }
    }
}
#[cfg(not(windows))]
fn main() {
    eprintln!("LaxSearch requires Windows 10/11 x64 and WebView2 Runtime.");
    std::process::exit(1);
}
