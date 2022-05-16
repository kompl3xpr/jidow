use std::fmt::{Debug, Display};

use crate::interpreter::error::RuntimeError;
use crate::parser::error::ParseError;
use crate::tokenizer::LexcialError;

#[derive(Clone)]
pub enum ScriptError {
    LexicalError(LexcialError),
    ParseError(ParseError),
    RuntimeError(RuntimeError),
}

impl Display for ScriptError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl std::error::Error for ScriptError {}

impl From<LexcialError> for ScriptError {
    fn from(e: LexcialError) -> Self {
        Self::LexicalError(e)
    }
}
impl From<ParseError> for ScriptError {
    fn from(e: ParseError) -> Self {
        Self::ParseError(e)
    }
}
impl From<RuntimeError> for ScriptError {
    fn from(e: RuntimeError) -> Self {
        Self::RuntimeError(e)
    }
}

impl Debug for ScriptError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LexicalError(e) => write!(f, "{:?}", e),
            Self::ParseError(e) => write!(f, "{:?}", e),
            Self::RuntimeError(e) => write!(f, "{:?}", e),
        }
    }
}
