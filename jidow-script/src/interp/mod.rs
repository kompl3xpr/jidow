#![allow(unused)]

use crate::ast::{Expr, Stmt};
use jidow_core::KeyCode;
use std::collections::HashMap;

mod env;
use env::Env;

pub struct Interperter<'ast> {
    ast: &'ast Stmt,
    env: Env<'ast>,
}

impl<'ast> Interperter<'ast> {
    pub fn new(ast: &'ast Stmt) -> Self {
        let env = Env::new();
        Self { ast, env }
    }
}
