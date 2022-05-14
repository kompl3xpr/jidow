use crate::ast::Expr;
use jidow_core::KeyCode;
use std::collections::{HashMap, LinkedList};

mod global;

pub struct Env<'a> {
    frame: Vec<Vec<&'a str>>,
    table: HashMap<&'a str, LinkedList<Value<'a>>>,
}

impl<'a> Env<'a> {
    pub fn new() -> Self {
        let frame = vec![vec![]];
        let table = HashMap::new();
        Self { frame, table }
    }
}

pub enum Value<'a> {
    Expr(&'a Expr),
    KeyCode(KeyCode),
    Func(Box<dyn Func + Send + Sync>),
    Object(Box<dyn Object + Send + Sync>),
}

pub trait Func {
    fn call(&mut self, args: Vec<Value>, env: &Env);
}

pub trait Object {
    fn send(&mut self, method: &str, args: Vec<Value>, env: &Env);
}
