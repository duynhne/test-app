use gpui::Window;
#[cfg(not(target_os = "macos"))]
use gpui::{px, size};
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
pub fn set(w: &mut Window, pinned: bool, height: f32) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    unsafe extern "C" {
        fn loi_panel(raw: *mut std::ffi::c_void, pinned: i32, height: f64);
    }
    if let Ok(handle) = HasWindowHandle::window_handle(&*w)
        && let RawWindowHandle::AppKit(v) = handle.as_raw()
    {
        // SAFETY: GPUI calls this on the main thread while the NSView handle is alive.
        // Panel.m neither retains the view nor calls Rust.
        unsafe { loi_panel(v.ns_view.as_ptr(), pinned as i32, height.into()) }
    }
}
#[cfg(not(target_os = "macos"))]
pub fn set(w: &mut Window, _: bool, height: f32) {
    if height > 0. {
        w.resize(size(w.viewport_size().width, px(height)))
    }
}
