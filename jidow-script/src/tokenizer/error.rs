use std::{error::Error, fmt::Display};

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct LexcialError {
    pub line: usize,
    pub col: usize,
    pub info: ErrorInfo,
}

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
        writeln!(f, "Ln {}, Col {}: {:?}", self.line, self.col, self.info)
    }
}

impl Error for LexcialError {}
