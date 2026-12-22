//! 32/64 位通用的 Get/SetWindowLongPtr 封装。
//!
//! 在 x86 目标下，windows-sys 中的 `SetWindowLongPtrW` / `GetWindowLongPtrW`
//! 实际是 `SetWindowLongW` / `GetWindowLongW` 的别名，参数和返回值为 `i32`；
//! 在 x64 下才是真正的 `isize` 版本。这里统一对外暴露 `isize`。

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetWindowLongPtrW, SetWindowLongPtrW, WINDOW_LONG_PTR_INDEX,
};

/// 设置窗口的附加数据（如 `GWLP_USERDATA`、`GWLP_WNDPROC`），返回旧值。
///
/// # Safety
///
/// - `hwnd` 必须是当前有效的窗口句柄。
/// - 当 `idx` 为 `GWLP_WNDPROC` 时，`val` 必须是签名正确的窗口过程函数地址。
/// - 当 `idx` 为 `GWLP_USERDATA` 时，调用方负责所存指针的生命周期及后续释放。
#[inline]
#[allow(clippy::unnecessary_cast)]
pub unsafe fn set_window_long_ptr(hwnd: HWND, idx: WINDOW_LONG_PTR_INDEX, val: isize) -> isize {
    // x86 下按位截断为 i32，x64 下原样传递
    unsafe { SetWindowLongPtrW(hwnd, idx, val as _) as isize }
}

/// 读取窗口的附加数据。
///
/// # Safety
///
/// - `hwnd` 必须是当前有效的窗口句柄。
/// - 若将返回值转换为指针或函数指针，调用方必须保证其类型与先前存入的一致。
#[inline]
#[allow(clippy::unnecessary_cast)]
pub unsafe fn get_window_long_ptr(hwnd: HWND, idx: WINDOW_LONG_PTR_INDEX) -> isize {
    // x86 下 i32 符号扩展为 isize（同为 4 字节，值不变）
    unsafe { GetWindowLongPtrW(hwnd, idx) as isize }
}
