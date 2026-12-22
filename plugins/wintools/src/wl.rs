//! 32/64 位通用的窗口长整型访问。签名统一为 isize/usize。
#![allow(non_snake_case)]

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging as wm;

/// # Safety
/// `h` 必须是有效窗口句柄。
#[inline]
pub unsafe fn GetWindowLongPtrW(h: HWND, i: wm::WINDOW_LONG_PTR_INDEX) -> isize {
    unsafe { wm::GetWindowLongPtrW(h, i) as isize }
}

/// # Safety
/// `h` 必须是有效窗口句柄；`GWLP_WNDPROC`/`GWLP_USERDATA` 时 `v` 必须是有效指针。
#[inline]
pub unsafe fn SetWindowLongPtrW(h: HWND, i: wm::WINDOW_LONG_PTR_INDEX, v: isize) -> isize {
    unsafe { wm::SetWindowLongPtrW(h, i, v as _) as isize }
}

/// # Safety
/// 同 [`GetWindowLongPtrW`]。
#[inline]
pub unsafe fn get_wl(h: HWND, i: wm::WINDOW_LONG_PTR_INDEX) -> isize {
    unsafe { GetWindowLongPtrW(h, i) }
}

/// # Safety
/// 同 [`SetWindowLongPtrW`]。
#[inline]
pub unsafe fn set_wl(h: HWND, i: wm::WINDOW_LONG_PTR_INDEX, v: isize) -> isize {
    unsafe { SetWindowLongPtrW(h, i, v) }
}
