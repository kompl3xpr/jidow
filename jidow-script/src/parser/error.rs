use crate::TokenInfo;

#[derive(Debug, Clone)]
pub enum ParseError {
    EndWhileParsing,
    UnexpectedToken(TokenInfo),
}
use ParseError::*;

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
