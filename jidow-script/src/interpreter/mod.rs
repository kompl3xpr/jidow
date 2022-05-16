mod env;
use env::Env;

mod expr;
mod stmt;
use stmt::ControlFlow;

use self::error::RuntimeError;
pub mod error;

pub type RuntimeResult<T> = Result<T, RuntimeError>;

pub struct Interpreter<'ast> {
    env: Env<'ast>,
    control: Option<ControlFlow>,
}

impl<'ast> Interpreter<'ast> {
    pub fn new() -> Self {
        let env = Env::new();
        let control = None;
        Self { env, control }
    }
}
