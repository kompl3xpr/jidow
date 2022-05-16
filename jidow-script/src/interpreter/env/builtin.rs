use crate::interpreter::expr::{Func, Value};
use crate::OUTPUT_SENDER;
use jidow_core as core;

impl<F: Fn(Vec<Value>) -> Value + Sync + Send> Func for F {
    fn call(&self, args: Vec<Value>) -> Value {
        self(args)
    }
}

pub fn key_down(args: Vec<Value>) -> Value {
    if let Some(Value::KeyCode(key)) = args.get(0) {
        return Value::Boolean(core::key_down(*key));
    }
    Value::Null
}

pub fn key_up(args: Vec<Value>) -> Value {
    if let Some(Value::KeyCode(key)) = args.get(0) {
        return Value::Boolean(core::key_up(*key));
    }
    Value::Null
}

pub fn key_input(args: Vec<Value>) -> Value {
    if let Some(Value::Str(s)) = args.get(0) {
        return Value::Boolean(core::key_input(s));
    }
    Value::Null
}

pub fn key_press(args: Vec<Value>) -> Value {
    if let Some(Value::KeyCode(key)) = args.get(0) {
        return Value::Boolean(core::key_press(*key));
    }
    Value::Null
}

pub fn move_cursor(args: Vec<Value>) -> Value {
    if let (Some(Value::Integer(dx)), Some(Value::Integer(dy))) = (args.get(0), args.get(1)) {
        return Value::Boolean(core::move_cursor(*dx, *dy));
    }
    Value::Null
}

pub fn cursor_pos(_: Vec<Value>) -> Value {
    let pos = core::cursor_pos();
    Value::Array(vec![
        Value::Integer(pos.x() as i32),
        Value::Integer(pos.y() as i32),
    ])
}

pub fn set_cursor_pos(args: Vec<Value>) -> Value {
    if let Some(Value::Array(pos)) = args.get(0) {
        if let (Some(Value::Integer(x)), Some(Value::Integer(y))) = (pos.get(0), pos.get(1)) {
            let result = core::set_cursor_pos([*x as usize, *y as usize]);
            return Value::Boolean(result);
        }
    }
    Value::Null
}

pub fn wheel_down(args: Vec<Value>) -> Value {
    if let Some(Value::Integer(n)) = args.get(0) {
        return Value::Boolean(core::wheel_down(*n as usize));
    }
    Value::Null
}

pub fn wheel_up(args: Vec<Value>) -> Value {
    if let Some(Value::Integer(n)) = args.get(0) {
        return Value::Boolean(core::wheel_up(*n as usize));
    }
    Value::Null
}

pub fn get_color(args: Vec<Value>) -> Value {
    if let Some(Value::Array(pos)) = args.get(0) {
        if let (Some(Value::Integer(x)), Some(Value::Integer(y))) = (pos.get(0), pos.get(1)) {
            let result = core::get_color([*x as usize, *y as usize]);
            return match result {
                Some(color) => Value::Color(color),
                None => Value::Null,
            };
        }
    }
    Value::Null
}

pub fn find_color(_: Vec<Value>) -> Value {
    todo!()
}

pub fn find_image(_: Vec<Value>) -> Value {
    todo!()
}

pub fn screen_height(_: Vec<Value>) -> Value {
    Value::Integer(core::screen_height() as i32)
}

pub fn screen_width(_: Vec<Value>) -> Value {
    Value::Integer(core::screen_width() as i32)
}

fn mouse_action(args: Vec<Value>, action: fn() -> bool) -> Value {
    let times = match args.get(0) {
        Some(Value::Integer(i)) => *i as usize,
        Some(_) => return Value::Null,
        None => 1,
    };
    Value::Boolean((0..times).map(|_| action()).all(|x| x))
}

pub fn lclick(args: Vec<Value>) -> Value {
    mouse_action(args, core::lclick)
}
pub fn rclick(args: Vec<Value>) -> Value {
    mouse_action(args, core::rclick)
}
pub fn mclick(args: Vec<Value>) -> Value {
    mouse_action(args, core::mclick)
}

pub fn lpress(args: Vec<Value>) -> Value {
    mouse_action(args, core::lpress)
}
pub fn rpress(args: Vec<Value>) -> Value {
    mouse_action(args, core::rpress)
}
pub fn mpress(args: Vec<Value>) -> Value {
    mouse_action(args, core::mpress)
}

pub fn lrelease(args: Vec<Value>) -> Value {
    mouse_action(args, core::lrelease)
}
pub fn rrelease(args: Vec<Value>) -> Value {
    mouse_action(args, core::rrelease)
}
pub fn mrelease(args: Vec<Value>) -> Value {
    mouse_action(args, core::mrelease)
}

pub fn sleep(args: Vec<Value>) -> Value {
    if let Some(Value::Duration(dur)) = args.get(0) {
        std::thread::sleep(*dur);
    }
    Value::Null
}

use std::fmt::Write;

fn print_val(buf: &mut String, val: Value) -> Result<(), std::fmt::Error> {
    match val {
        Value::Null => write!(buf, "null"),
        Value::Array(vals) => {
            write!(buf, "[ ")?;
            for v in vals {
                print_val(buf, v)?;
                write!(buf, " ")?;
            }
            write!(buf, "]")
        }
        Value::Color(color) => write!(buf, "{:?}", color),
        Value::Duration(dur) => write!(buf, "{:?}", dur),
        Value::Boolean(b) => write!(buf, "{}", b),
        Value::Integer(i) => write!(buf, "{}", i),
        Value::Float(f) => write!(buf, "{}", f),
        Value::Str(s) => write!(buf, "{}", s),
        Value::KeyCode(k) => write!(buf, "{:?}", k),
        Value::Func(_) => write!(buf, "<Function>"),
        Value::Object(_) => write!(buf, "<Object>"),
    }
}

fn _print(args: Vec<Value>) -> Result<String, std::fmt::Error> {
    let mut buf = String::new();
    for val in args {
        print_val(&mut buf, val)?;
        write!(buf, " ")?;
    }
    write!(buf, "\n")?;
    Ok(buf)
}

pub fn print(args: Vec<Value>) -> Value {
    if let Some(sender) = OUTPUT_SENDER.get() {
        if let Ok(output) = _print(args) {
            println!("SENDING OUTPUT: {:?}", output);
            sender.send(output).ok();
        }
    }
    Value::Null
}
