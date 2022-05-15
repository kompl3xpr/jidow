use crate::interp::expr::{Func, Value};
use jidow_core as core;

impl<F: Fn(Vec<Value>) -> Value + Sync + Send> Func for F {
    fn call(&self, args: Vec<Value>) -> Value {
        self(args)
    }
}


pub fn key_down(args: Vec<Value>) -> Value {
    todo!()
}
pub fn key_up(args: Vec<Value>) -> Value {
    todo!()
}
pub fn key_input(args: Vec<Value>) -> Value {
    todo!()
}
pub fn key_press(args: Vec<Value>) -> Value {
    todo!()
}

pub fn move_cursor(args: Vec<Value>) -> Value {
    todo!()
}
pub fn cursor_pos(args: Vec<Value>) -> Value {
    todo!()
}
pub fn set_cursor_pos(args: Vec<Value>) -> Value {
    todo!()
}
pub fn wheel_down(args: Vec<Value>) -> Value {
    todo!()
}
pub fn wheel_up(args: Vec<Value>) -> Value {
    todo!()
}

pub fn get_color(args: Vec<Value>) -> Value {
    todo!()
}
pub fn find_color(args: Vec<Value>) -> Value {
    todo!()
}
pub fn find_image(args: Vec<Value>) -> Value {
    todo!()
}
pub fn screen_height(args: Vec<Value>) -> Value {
    todo!()
}
pub fn screen_width(args: Vec<Value>) -> Value {
    todo!()
}

pub fn lclick(args: Vec<Value>) -> bool {
    todo!()
}
pub fn rclick(args: Vec<Value>) -> bool {
    todo!()
}
pub fn mclick(args: Vec<Value>) -> bool {
    todo!()
}

pub fn lpress(args: Vec<Value>) -> bool {
    todo!()
}
pub fn rpress(args: Vec<Value>) -> bool {
    todo!()
}
pub fn mpress(args: Vec<Value>) -> bool {
    todo!()
}

pub fn lrelease(args: Vec<Value>) -> bool {
    todo!()
}
pub fn rrelease(args: Vec<Value>) -> bool {
    todo!()
}
pub fn mrelease(args: Vec<Value>) -> bool {
    todo!()
}
