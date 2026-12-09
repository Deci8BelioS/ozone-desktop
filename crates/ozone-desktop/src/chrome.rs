use gpui::Window;

#[cfg(windows)]
pub fn theme(window: &Window, dark: bool) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(hwnd: isize, attribute: u32, value: *const i32, size: u32) -> i32;
    }

    const USE_IMMERSIVE_DARK_MODE: u32 = 20;
    if let Ok(handle) = HasWindowHandle::window_handle(window) {
        if let RawWindowHandle::Win32(handle) = handle.as_raw() {
            let value = i32::from(dark);
            // GPUI owns a live HWND. DWM copies the BOOL during this call.
            unsafe {
                DwmSetWindowAttribute(
                    handle.hwnd.get(),
                    USE_IMMERSIVE_DARK_MODE,
                    &value,
                    std::mem::size_of_val(&value) as u32,
                );
            }
        }
    }
}

#[cfg(not(windows))]
pub fn theme(_: &Window, _: bool) {}
