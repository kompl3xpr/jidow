use crate::{ast::Stmt, locate::Located};

mod env;
use env::Env;

mod expr;
mod stmt;
use stmt::ControlFlow;

use self::error::RuntimeError;
pub mod error;

pub type RuntimeResult<T> = Result<T, RuntimeError>;

pub struct Interpreter<'ast> {
    ast: &'ast Located<Stmt>,
    env: Env<'ast>,
    control: Option<ControlFlow>,
}

impl<'ast> Interpreter<'ast> {
    pub fn new(ast: &'ast Located<Stmt>) -> Self {
        let env = Env::new();
        let control = None;
        Self { ast, env, control }
    }
    pub fn run(&mut self) -> RuntimeResult<()> {
        self.exec(self.ast)
    }
}
