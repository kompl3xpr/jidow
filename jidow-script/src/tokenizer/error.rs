use std::{error::Error, fmt::Display};

use crate::locate::Located;

#[derive(Debug, Clone)]
pub struct LexcialError(pub Located<ErrorInfo>);

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum ErrorInfo {
    UnexpectedCharInBeginState(char),

    UnexpectedCharInNumericState(char),
    FailedToParseFloat(String),
    FailedToParseInteger(String),

    UnexpectedCharInPunctuationState(char),

    InvalidCharToEscapeInString(char),
    EmptyInStringState,

    EmptyInHexColorState,
    UnexpectedCharInHexColorState(char),

    EmptyInDurationState,
    UnexpectedCharInDurationState(char),

    TabAsIndent,
    IndentNotWithFourBlank,
}

impl Display for LexcialError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.0)
    }
}

impl Error for LexcialError {}
