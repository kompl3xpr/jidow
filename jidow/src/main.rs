#![allow(unused)]

use jidow_core::*;
use std::thread::sleep;
use std::time::Duration;

fn main() {
    for _ in 0..2 {
        set_cursor_pos([0, 0]);
        println!("{:?}", cursor_pos());
        sleep(Duration::from_millis(300));
        for _ in 0..40 {
            move_cursor(10, 10);
            sleep(Duration::from_millis(50));
        }
        println!("{:?}", cursor_pos());
        sleep(Duration::from_millis(300));
    }
    wheel_up(1);
    println!("{:?}", get_color([100, 100]));
}
