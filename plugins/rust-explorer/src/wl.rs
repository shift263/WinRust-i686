//! 32/64 位通用的窗口/类长整型访问，签名统一为 isize/usize。
#![allow(non_snake_case, dead_code)]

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

/// # Safety
/// `h` 必须是有效窗口句柄；`v` 必须是该索引要求的有效值（如画刷句柄）。
#[cfg(target_pointer_width = "64")]
#[inline]
pub unsafe fn SetClassLongPtrW(h: HWND, i: wm::GET_CLASS_LONG_INDEX, v: isize) -> usize {
    unsafe { wm::SetClassLongPtrW(h, i, v) }
}

/// # Safety
/// `h` 必须是有效窗口句柄；`v` 必须是该索引要求的有效值（如画刷句柄）。
#[cfg(target_pointer_width = "32")]
#[inline]
pub unsafe fn SetClassLongPtrW(h: HWND, i: wm::GET_CLASS_LONG_INDEX, v: isize) -> usize {
    unsafe { wm::SetClassLongW(h, i, v as i32) as usize }
}
