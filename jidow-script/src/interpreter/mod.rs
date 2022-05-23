mod env;
use env::Env;

mod expr;
mod func;
mod stmt;
use stmt::ControlFlow;

use crate::{parser::ast::Expr, locate::Located};

use self::{error::RuntimeError, func::Function};
pub mod error;

pub type RuntimeResult<T> = Result<T, RuntimeError>;

pub struct Interpreter<'ast> {
    env: Env<'ast>,
    control: Option<ControlFlow>,
    in_func: Option<Function<'ast>>,
    ret: Option<&'ast Located<Expr>>,
}

impl<'ast> Interpreter<'ast> {
    pub fn new() -> Self {
        Self {
            env: Env::new(),
            control: None,
            ret: None,
            in_func: None,
        }
    }
}
