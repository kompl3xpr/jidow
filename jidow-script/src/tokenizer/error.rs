use std::{error::Error, fmt::Display};

#[derive(Debug, PartialEq, Eq)]
pub struct LexcialError {
    pub(super) line: usize,
    pub(super) col: usize,
    pub(super) info: ErrorInfo,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ErrorInfo {
    EmptyInBeginState,
    UnexpectedCharInBeginState(char),

    EmptyInNumericState,
    UnexpectedCharInNumericState(char),
    FailedToParseFloat(String),
    FailedToParseInteger(String),

    UnexpectedCharInPunctuationState(char),

    InvalidCharToEscapeInString(char),
    EmptyInStringState,
    UnexpectedCharInStringState(char),

    EmptyInHexColorState,
    UnexpectedCharInHexColorState(char),

    EmptyInDurationState,
    UnexpectedCharInDurationState(char),

    TabAsIndent,
    IndentNotWithFourBlank,
}

impl Display for LexcialError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            _ => todo!(),
        }
    }
}

impl Error for LexcialError {}
