// common/src/wnd.rs
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetWindowLongPtrW, SetWindowLongPtrW, WINDOW_LONG_PTR_INDEX,
};

/// 32/64 位通用：x86 下 windows-sys 把它映射到 SetWindowLongW(i32)
#[inline]
#[allow(clippy::unnecessary_cast)]
pub unsafe fn set_window_long_ptr(hwnd: HWND, idx: WINDOW_LONG_PTR_INDEX, val: isize) -> isize {
    SetWindowLongPtrW(hwnd, idx, val as _) as isize
}

#[inline]
#[allow(clippy::unnecessary_cast)]
pub unsafe fn get_window_long_ptr(hwnd: HWND, idx: WINDOW_LONG_PTR_INDEX) -> isize {
    GetWindowLongPtrW(hwnd, idx) as isize
}
