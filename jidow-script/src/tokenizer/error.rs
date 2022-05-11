use std::{error::Error, fmt::Display};

#[derive(Debug, PartialEq, Eq)]
pub struct LexcialError {
    pub(super)line: usize,
    pub(super)column: usize,
    pub(super)info: ErrorInfo,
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

    EmptyInStringState,
    UnexpectedCharInStringState(char),
}

impl Display for LexcialError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            _ => todo!(),
        }
    }
}

impl Error for LexcialError { }