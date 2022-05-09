use super::key::WindowsKeyCode;
use crate::key::KeyCode;
use std::{
    mem::{size_of, MaybeUninit},
    ptr::addr_of_mut,
};

use km::{SendInput, INPUT};
use windows_sys::Win32::UI::Input::KeyboardAndMouse as km;

pub(super) enum KeyboardEvent {
    KeyDown,
    KeyUp,
}

pub(super) fn send_keyboard_input(key_code: KeyCode, event: KeyboardEvent) {
    unsafe {
        let mut input = MaybeUninit::<INPUT>::zeroed();
        let p_input = input.as_mut_ptr();
        addr_of_mut!((*p_input).r#type).write(km::INPUT_KEYBOARD);
        addr_of_mut!((*p_input).Anonymous.ki.wVk).write(WindowsKeyCode::from(key_code).inner());
        match event {
            KeyboardEvent::KeyDown => (),
            KeyboardEvent::KeyUp => {
                addr_of_mut!((*p_input).Anonymous.ki.dwFlags).write(km::KEYEVENTF_KEYUP)
            }
        }
        SendInput(1, input.as_ptr(), size_of::<INPUT>() as i32);
    }
}