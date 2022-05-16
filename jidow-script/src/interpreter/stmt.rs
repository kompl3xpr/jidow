use super::{
    env::{Scope, GLOBAL},
    error::ErrorInfo::*,
    expr::Value,
    Interpreter, RuntimeResult,
};
use crate::{ast::Stmt, locate::Located};

#[derive(Debug, Clone, Copy)]
pub(super) enum ControlFlow {
    Break,
    Continue,
}

impl<'a> Interpreter<'a> {
    pub(super) fn exec(&mut self, stmt: &'a Located<Stmt>) -> RuntimeResult<()> {
        match stmt.as_inner() {
            Stmt::Block(stmts) => {
                // RAII is used here, which means that
                // variables in the scope will be removed when `scope` drops.
                let mut scope = Scope::new(self);
                for stmt in stmts {
                    scope.exec(stmt)?;
                    if let Some(_) = scope.control {
                        return Ok(());
                    }
                }
            }
            Stmt::LetBe(var, expr) => {
                let value = self.eval(expr)?;
                if GLOBAL.contains_key(var.as_inner().as_str()) {
                    return Err(var.here(AttemptToShadowGlobalVar(var.cloned().into_inner())))?;
                }
                self.env.insert(var.as_inner(), value);
            }
            Stmt::ExprStmt(expr) => {
                self.eval(expr)?;
            }
            Stmt::None => {}

            Stmt::SetTo(var, expr) => {
                let value = self.eval(expr)?;
                match self.env.get_mut(var.as_inner()) {
                    Ok(Some(val)) => *val = value,
                    Ok(None) => return Err(var.here(VariableNotFound(var.cloned().into_inner())))?,
                    Err(()) => {
                        return Err(var.here(AttemptToModifyGlobalVar(var.cloned().into_inner())))?
                    }
                }
            }

            Stmt::Condition { arms, other } => {
                for (expr, body) in arms {
                    match self.eval(expr)? {
                        Value::Boolean(true) => return self.exec(body),
                        Value::Boolean(_) => continue,
                        x => return Err(expr.here(TypeError("Boolean", x.type_name())))?,
                    }
                }
                if let Some(other) = other {
                    self.exec(other)?;
                }
            }

            Stmt::ForLoop { item, array, body } => {
                let values = match self.eval(array)? {
                    Value::Array(x) => x,
                    other => return Err(array.here(TypeError("Array", other.type_name())))?,
                };
                for val in values {
                    let mut scope = Scope::new(self);
                    scope.env.insert(item.as_inner(), val);
                    scope.exec(body)?;
                    if let Some(control) = scope.control {
                        scope.control = None;
                        match control {
                            ControlFlow::Break => break,
                            ControlFlow::Continue => continue,
                        }
                    }
                }
            }

            Stmt::WhileLoop { cond, body } => loop {
                match self.eval(cond)? {
                    Value::Boolean(true) => (),
                    Value::Boolean(false) => break,
                    other => return Err(cond.here(TypeError("Boolean", other.type_name())))?,
                }
                self.exec(body)?;
                if let Some(control) = self.control {
                    self.control = None;
                    match control {
                        ControlFlow::Break => break,
                        ControlFlow::Continue => continue,
                    }
                }
            },

            Stmt::Break => self.control = Some(ControlFlow::Break),
            Stmt::Continue => self.control = Some(ControlFlow::Continue),
        }
        Ok(())
    }
}
