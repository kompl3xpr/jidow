mod pos;
mod image;
mod color;
mod key;

use key::MouseButton;
pub use pos::Pos;
pub use image::Image;
pub use color::Color;
pub use key::KeyCode;

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "windows")]
use windows as native;
#[cfg(target_os = "linux")]
use linux as native;
#[cfg(target_os = "macos")]
use macos as native;

pub use native::{keyboard, mouse, screen};

#[allow(unused)]
use native::{
    keyboard::{down, up, press as key_press, input},
    mouse::{click, release, press, move_to, pos, set_pos, scroll_up, scroll_down},
    screen::{color, find_color, find_image, height, width},
};
