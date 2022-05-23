use crate::{locate::Located, parser::ast::{Stmt, Expr}};

use super::{env::Env, error::{RuntimeError, ErrorInfo::*}, expr::Value, Interpreter};

#[derive(Clone)]
pub struct Function<'ast> {
    params: Vec<&'ast str>,
    body: &'ast Located<Stmt>,
    pub env: Env<'ast>,
}

impl<'a> Function<'a> {
    pub(super) fn new(params: Vec<&'a str>, body: &'a Located<Stmt>, itp: &Interpreter) -> Self {
        let env = Env::new();
        Self { params, body, env }
    }

    pub(super) fn call(self, args: Vec<Value<'a>>) -> Result<Value<'a>, RuntimeError> {
        let mut itp = Interpreter::in_func(self, args);
        loop {
            match itp.apply()? {
                None => return Ok(Value::Null),
                Some(expr) => match expr.as_inner() {
                    Expr::Call(f, args) => {
                        let args: Result<_, _> = args.iter().map(|x| itp.eval(x)).collect();
                        match f.as_inner() {
                            Expr::FnSelf => itp.update_args(args?),
                            _ => match itp.eval(f)? {
                                Value::Func(func) => itp = Interpreter::in_func(func, args?),
                                Value::BuiltinFunc(_) => return itp.eval(expr),
                                other => Err(f.here(TypeError("Function", other.type_name())))?,
                            }
                        }
                    }
                    _ => return itp.eval(expr),
                }
            }
        }
    }
}

impl<'ast> Interpreter<'ast> {
    fn in_func(f: Function<'ast>, args: Vec<Value<'ast>>) -> Self {
        let mut env = f.env.clone();
        let args = f.params.iter().zip(args);
        args.for_each(|(symbol, val)| env.insert(symbol, val));

        Self {
            env,
            control: None,
            in_func: Some(f),
            ret: None,
        }
    }

    fn apply(&mut self) -> Result<Option<&'ast Located<Expr>>, RuntimeError> {
        self.exec(self.in_func.as_ref().unwrap().body)?;
        Ok(self.ret)
    }

    fn update_args(&mut self, args: Vec<Value<'ast>>) {
        let mut env = self.in_func.as_ref().unwrap().env.clone();
        let args = self.in_func.as_ref().unwrap().params.iter().zip(args);
        args.for_each(|(symbol, val)| env.insert(symbol, val));

        self.env = env;
    }
}
