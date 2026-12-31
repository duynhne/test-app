use gpui::Window;
#[cfg(not(target_os = "macos"))]
use gpui::{px, size};
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
pub fn set(w: &mut Window, pinned: bool, height: f32) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    // GPUI still uses a titled AppKit panel for titlebar: None.
    w.set_native_titlebar_visibility(false);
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

#[cfg(all(test, feature = "screenshots"))]
thread_local! { pub static DRAGS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) }; }

pub fn begin_drag(_: &gpui::MouseDownEvent, window: &mut Window, cx: &mut gpui::App) {
    cx.stop_propagation();
    #[cfg(all(test, feature = "screenshots"))]
    {
        let _ = window;
        DRAGS.set(DRAGS.get() + 1);
    }
    #[cfg(not(all(test, feature = "screenshots")))]
    window.start_window_move();
}
