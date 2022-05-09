mod pos;
mod image;
mod color;
mod key;

use std::time::Duration;
use key::MousePart;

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
pub fn native_commands() -> Box<dyn Commands> {
    Box::new(windows::Commands)
}
#[cfg(target_os = "linux")]
pub fn native_commands() -> Box<dyn Commands> {
    todo!("Linux will be supported later!")
}
#[cfg(target_os = "macos")]
pub fn native_commands() -> Box<dyn Commands> {
    todo!("Mac OS will be supported later!")
}

pub trait Cursor {
    fn click(&self, part: MousePart, dur: Option<Duration>, count: Option<usize>);
    fn press(&self, part: MousePart);
    fn release(&self, part: MousePart);

    fn pos(&self) -> Pos;
    fn move_to(&self, pos: Pos);
    fn scroll_up(&self, count: usize);
    fn scroll_down(&self, count: usize);
}

pub trait Screen {
    fn image(&self, pos1: Pos, pos2: Pos) -> Image;
    fn color(&self, pos: Pos) -> Color;
    fn find_image(&self, e: &Image) -> Vec<Pos>;
    fn find_color(&self, c: Color) -> Vec<Pos>;
    fn width(&self) -> usize;
    fn height(&self) -> usize;
}

pub trait Keyboard {
    fn up(&self, key: KeyCode);
    fn down(&self, key: KeyCode);
    fn press(&self, key: KeyCode, dur: Option<Duration>, count: Option<usize>);
    fn input(&self, text: &str);
}

pub trait Commands {
    fn sleep(&self, dur: Option<Duration>);

    fn cursor(&self) -> Box<dyn Cursor>;
    fn screen(&self) -> Box<dyn Screen>;
    fn keyboard(&self) -> Box<dyn Keyboard>;
}
