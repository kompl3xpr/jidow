mod env;
use env::Env;

mod expr;
mod func;
mod stmt;
use stmt::ControlFlow;

use crate::{parser::ast::Expr, locate::Located};

use self::{error::RuntimeError};
pub mod error;

pub type RuntimeResult<T> = Result<T, RuntimeError>;

pub struct Interpreter<'ast> {
    env: Env<'ast>,
    control: Option<ControlFlow>,
    ret: Option<&'ast Located<Expr>>,
}

impl<'ast> Interpreter<'ast> {
    pub fn new() -> Self {
        Self::from_env(Env::new())
    }

    pub fn from_env(env: Env<'ast>) -> Self {
        let control = None;
        let ret = None;
        Self { env, control, ret}
    }
}
