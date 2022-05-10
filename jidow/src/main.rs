use jidow_core::{keyboard, KeyCode};
use std::thread::sleep;
use std::time::Duration;

fn main() {
    keyboard::down(KeyCode::LShift);
    keyboard::press(KeyCode::A);
    sleep(Duration::from_millis(300));
    keyboard::input("a测试aa");
    sleep(Duration::from_millis(300));
    keyboard::press(KeyCode::A);
    keyboard::up(KeyCode::LShift);
}
