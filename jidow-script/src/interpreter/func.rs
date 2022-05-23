use crate::{locate::Located, parser::ast::{Stmt, Expr}};

use super::{env::Env, error::RuntimeError, expr::Value, Interpreter};

#[derive(Clone)]
pub struct Function<'ast> {
    params: Vec<&'ast str>,
    body: &'ast Located<Stmt>,
    env: Env<'ast>,
}

impl<'a> Function<'a> {
    pub(super) fn new(params: Vec<&'a str>, body: &'a Located<Stmt>, itp: &Interpreter) -> Self {
        let env = Env::new();
        Self { params, body, env }
    }

    pub(super) fn call(&self, args: Vec<Value<'a>>) -> Result<Value<'a>, RuntimeError> {
        let mut env = self.env.clone();
        self.params
            .iter()
            .zip(args)
            .for_each(|(symbol, val)| env.insert(symbol, val));
        let mut itp = Interpreter::from_env(env);
        let body = self.body;
        loop {
            itp.exec(body)?;
            match itp.ret {
                Some(expr) => match expr.as_inner() {
                    Expr::Call(f, args) => {
                        todo!()
                    }
                    _ => return itp.eval(expr),
                }
                None => return Ok(Value::Null),
            }
        }
    }
}
