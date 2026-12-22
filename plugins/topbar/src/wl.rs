//! 32/64 位通用的 Get/SetWindowLongPtrW、GetClassLongPtrW。
//! 名字与 windows-sys 相同、签名统一为 isize/usize，
//! 显式 `use` 会覆盖 `windows_sys::...::*` 的 glob 导入，调用处无需改动。
#![allow(non_snake_case)]

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging as wm;

/// # Safety
/// `h` 必须是有效窗口句柄（与 Win32 `GetWindowLongPtrW` 相同的前提）。
#[inline]
pub unsafe fn GetWindowLongPtrW(h: HWND, i: wm::WINDOW_LONG_PTR_INDEX) -> isize {
    unsafe { wm::GetWindowLongPtrW(h, i) as isize }
}

/// # Safety
/// `h` 必须是有效窗口句柄；若 `i` 为 `GWLP_WNDPROC`/`GWLP_USERDATA`，
/// `v` 必须是调用方保证有效的函数指针或数据指针。
#[inline]
pub unsafe fn SetWindowLongPtrW(h: HWND, i: wm::WINDOW_LONG_PTR_INDEX, v: isize) -> isize {
    unsafe { wm::SetWindowLongPtrW(h, i, v as _) as isize }
}

/// # Safety
/// `h` 必须是有效窗口句柄。
#[cfg(target_pointer_width = "64")]
#[inline]
pub unsafe fn GetClassLongPtrW(h: HWND, i: wm::GET_CLASS_LONG_INDEX) -> usize {
    unsafe { wm::GetClassLongPtrW(h, i) }
}

/// # Safety
/// `h` 必须是有效窗口句柄。
#[cfg(target_pointer_width = "32")]
#[inline]
pub unsafe fn GetClassLongPtrW(h: HWND, i: wm::GET_CLASS_LONG_INDEX) -> usize {
    unsafe { wm::GetClassLongW(h, i) as usize }
}
