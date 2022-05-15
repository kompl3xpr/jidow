use super::{error::RuntimeError::*, Interpreter, RuntimeResult};
use crate::ast::Expr::{self, Add, And, Div, Eq, Geq, Gt, Leq, Lt, Mul, Or, Pow, Rem, Sub};
use jidow_core::{Color, KeyCode};
use std::time::Duration;

#[derive(Clone)]
pub enum Value {
    Null,
    Array(Vec<Value>),
    Color(Color),
    Duration(Duration),
    Boolean(bool),
    Integer(i32),
    Float(f64),
    Str(String),
    KeyCode(KeyCode),
    Func(&'static dyn Func),
    Object(&'static dyn Object),
}

impl Value {
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Null => "Null",
            Value::Array(_) => "Array",
            Value::Color(_) => "Color",
            Value::Duration(_) => "Duration",
            Value::Boolean(_) => "Boolean",
            Value::Integer(_) => "Integer",
            Value::Float(_) => "Float",
            Value::Str(_) => "String",
            Value::KeyCode(_) => "Key Code",
            Value::Func(_) => "Function",
            Value::Object(_) => "Object",
        }
    }
}

pub trait Func: Send + Sync {
    fn call(&self, args: Vec<Value>) -> Value;
}

pub trait Object: Send + Sync {
    fn access(&self, member: &str) -> Option<Value>;
}

impl<'a> Interpreter<'a> {
    pub(super) fn eval(&mut self, expr: &Expr) -> RuntimeResult<Value> {
        match expr {
            Expr::HexColor(x) => Ok(Value::Color(Color::rgb_from_u32(*x))),
            Expr::Duration(x) => Ok(Value::Duration(*x)),
            Expr::LitInt(x) => Ok(Value::Integer(*x as i32)),
            Expr::LitFloat(x) => Ok(Value::Float(*x)),
            Expr::LitStr(x) => Ok(Value::Str(x.clone())),
            Expr::True => Ok(Value::Boolean(true)),
            Expr::False => Ok(Value::Boolean(false)),
            Expr::LitArr(xs) => Ok(Value::Array(
                xs.iter()
                    .map(|x| self.eval(x))
                    .collect::<Result<Vec<_>, _>>()?,
            )),
            Expr::Neg(x) => match self.eval(x)? {
                Value::Integer(i) => Ok(Value::Integer(-i)),
                Value::Float(f) => Ok(Value::Float(-f)),
                other => Err(TypeError("Numeric", other.type_name())),
            },

            Pow(x, y) | Mul(x, y) | Div(x, y) | Add(x, y) | Sub(x, y) | Rem(x, y) => {
                type IntFn = &'static dyn Fn(i32, i32) -> i32;
                type FltFn = &'static dyn Fn(f64, f64) -> f64;
                let (int_fn, flt_fn): (IntFn, FltFn) = match expr {
                    Pow(_, _) => (&|x, y| x.pow(y as u32), &f64::powf),
                    Mul(_, _) => (&|x, y| x * y, &|x, y| x * y),
                    Div(_, _) => (&|x, y| x / y, &|x, y| x / y),
                    Add(_, _) => (&|x, y| x + y, &|x, y| x + y),
                    Sub(_, _) => (&|x, y| x - y, &|x, y| x - y),
                    Rem(_, _) => (&|x, y| x % y, &|x, y| x % y),
                    _ => unreachable!(),
                };
                match (self.eval(x)?, self.eval(y)?) {
                    (Value::Integer(x), Value::Integer(y)) => Ok(Value::Integer(int_fn(x, y))),
                    (Value::Integer(x), Value::Float(y)) => Ok(Value::Float(flt_fn(x as f64, y))),
                    (Value::Float(x), Value::Integer(y)) => Ok(Value::Float(flt_fn(x, y as f64))),
                    (Value::Float(x), Value::Float(y)) => Ok(Value::Float(flt_fn(x, y))),
                    (x, Value::Integer(_) | Value::Float(_)) | (_, x) => {
                        Err(TypeError("Number", x.type_name()))
                    }
                }
            }

            Expr::Not(x) => match self.eval(x)? {
                Value::Boolean(x) => Ok(Value::Boolean(!x)),
                other => Err(TypeError("Boolean", other.type_name())),
            },

            And(x, y) | Or(x, y) => {
                let op: &'static dyn Fn(bool, bool) -> bool = match expr {
                    And(_, _) => &|x, y| x && y,
                    Or(_, _) => &|x, y| x || y,
                    _ => unreachable!(),
                };
                match (self.eval(x)?, self.eval(y)?) {
                    (Value::Boolean(x), Value::Boolean(y)) => Ok(Value::Boolean(op(x, y))),
                    (x, Value::Boolean(_)) | (_, x) => Err(TypeError("Boolean", x.type_name())),
                }
            }

            Lt(x, y) | Gt(x, y) | Eq(x, y) | Leq(x, y) | Geq(x, y) => {
                type IntFn = &'static dyn Fn(i32, i32) -> bool;
                type FltFn = &'static dyn Fn(f64, f64) -> bool;
                let (int_fn, flt_fn): (IntFn, FltFn) = match expr {
                    Lt(_, _) => (&|x, y| x < y, &|x, y| x < y),
                    Gt(_, _) => (&|x, y| x > y, &|x, y| x > y),
                    Leq(_, _) => (&|x, y| x <= y, &|x, y| x <= y),
                    Geq(_, _) => (&|x, y| x >= y, &|x, y| x >= y),
                    Eq(_, _) => (&|x, y| x == y, &|x, y| x == y),
                    _ => unreachable!(),
                };
                match (self.eval(x)?, self.eval(y)?) {
                    (Value::Integer(x), Value::Integer(y)) => Ok(Value::Boolean(int_fn(x, y))),
                    (Value::Integer(x), Value::Float(y)) => Ok(Value::Boolean(flt_fn(x as f64, y))),
                    (Value::Float(x), Value::Integer(y)) => Ok(Value::Boolean(flt_fn(x, y as f64))),
                    (Value::Float(x), Value::Float(y)) => Ok(Value::Boolean(flt_fn(x, y))),
                    (x, Value::Integer(_) | Value::Float(_)) | (_, x) => {
                        Err(TypeError("Number", x.type_name()))
                    }
                }
            }

            Expr::Var(var) => {
                // to be optimized...
                let value = self.env.get(var).cloned();
                value.ok_or(VariableNotFound(var.into()))
            }

            Expr::Access(obj, member) => match self.eval(obj)? {
                Value::Object(obj) => obj
                    .access(member)
                    .ok_or(MemberNotFoundInObject(member.into())),
                other => Err(TypeError("Object", other.type_name())),
            },

            Expr::Index(arr, idx) => match (self.eval(arr)?, self.eval(idx)?) {
                (Value::Array(arr), Value::Integer(idx)) => {
                    arr.get(idx as usize).cloned().ok_or(IndexOutOfBounds(idx))
                }
                (x, Value::Integer(_)) => Err(TypeError("Array", x.type_name())),
                (_, x) => Err(TypeError("Integer", x.type_name())),
            },

            Expr::Call(func, args) => {
                let args = args
                    .into_iter()
                    .map(|a| self.eval(a))
                    .collect::<Result<Vec<_>, _>>()?;
                match self.eval(func)? {
                    Value::Func(func) => Ok(func.call(args)),
                    other => Err(TypeError("Function", other.type_name())),
                }
            }
        }
    }
}
