use std::fmt::Display;

use crate::TokenInfo;

#[derive(Debug, Clone)]
pub enum ParseError {
    FailedToParseAll,
    EndWhileParsing,
    UnexpectedToken(TokenInfo),
}
use ParseError::*;

impl Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl std::error::Error for ParseError {}

impl ParseError {
    pub fn merge(self, other: ParseError) -> Self {
        match (self, other) {
            (UnexpectedToken(x), UnexpectedToken(y)) => {
                if x.line > y.line || (x.line == y.line && x.col > y.col) {
                    return UnexpectedToken(x);
                }
                UnexpectedToken(y)
            }
            _ => EndWhileParsing,
        }
    }
}
