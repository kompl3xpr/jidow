use std::mem::size_of;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{SendInput, INPUT};

pub mod keyboard;
pub mod mouse;
pub mod screen;

pub(super) unsafe fn send_input(input: &INPUT) -> bool {
    SendInput(1, input as *const _, size_of::<INPUT>() as i32) == 1
}