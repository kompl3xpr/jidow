use std::fmt::Write;

use crate::{interpreter::expr::Value, OUTPUT_SENDER};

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
        Value::Range(_, _, _) => write!(buf, "<Range>"),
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
            sender.send(output).ok();
        }
    }
    Value::Null
}

pub fn range(args: Vec<Value>) -> Value {
    if let (Some(Value::Integer(begin)), Some(Value::Integer(end))) = (args.get(0), args.get(1)) {
        let step = match args.get(2) {
            Some(Value::Integer(step)) => Some(*step),
            _ => None,
        };
        return Value::Range(*begin, *end, step);
    }
    Value::Null
}