mod error;
mod test;
pub mod tokens;
pub use error::LexcialError;
use std::cmp::Ordering::*;

use crate::INDENT;
const NEG_INDENT: i32 = -INDENT;

use self::{
    error::ErrorInfo::{self, *},
    other::SpaceState,
    tokens::Token,
};
use std::{
    io::{BufRead, BufReader, Read},
    iter::Peekable,
    str::Chars,
};

#[derive(Debug, Clone)]
pub struct TokenInfo {
    pub token: Token,
    pub line: usize,
    pub col: usize,
}

impl TokenInfo {
    pub(super) fn new(token: Token, line: usize, col: usize) -> Self {
        Self { token, line, col }
    }
    pub(super) fn replaced(&self, token: Token) -> Self {
        Self {
            token,
            line: self.line,
            col: self.col,
        }
    }
}

pub struct Tokenizer<'src> {
    chars: Peekable<Chars<'src>>,
    buf: Vec<char>,
    line: usize,
    col: usize,
    last_col: usize,
}

pub(super) mod duration;
pub(super) mod key_ident;
pub(super) mod numeric;
pub(super) mod other;
pub(super) mod punct;
pub(super) mod utils;

impl<'a> Tokenizer<'a> {
    pub fn new(text: &'a str) -> Self {
        Self {
            chars: text.chars().peekable(),
            buf: Vec::new(),
            line: 0,
            col: 0,
            last_col: 0,
        }
    }

    pub(crate) fn try_tokenize(&mut self) -> Result<Vec<TokenInfo>, LexcialError> {
        let mut tokens = vec![TokenInfo::new(Token::ScopeBegin, 0, 0)];
        let mut last_indent: Option<TokenInfo> = None;
        let mut indent_stack: Vec<i32> = vec![0];

        while let Some(result) = self.next_token() {
            let info = result?;
            match info.token {
                Token::Space => continue,
                Token::Indent(n) => {
                    last_indent = Some(info);
                    continue;
                }
                _ => (),
            }

            let indent_info = last_indent.take();
            if indent_info.is_none() {
                tokens.push(info);
                continue;
            }
            let indent_info = unsafe { indent_info.unwrap_unchecked() };

            tokens.push(indent_info.replaced(Token::StmtEnd));
            let n = match indent_info.token {
                Token::Indent(n) => n,
                _ => unreachable!(),
            };
            match n as i32 - indent_stack.last().unwrap() {
                INDENT => {
                    indent_stack.push(n as i32);
                    tokens.push(indent_info.replaced(Token::ScopeBegin));
                }
                NEG_INDENT => {
                    indent_stack.pop();
                    tokens.push(indent_info.replaced(Token::ScopeEnd));
                }
                0 => (),
                _ => return Err(self.fail(IndentNotWithFourBlank)),
            }
            tokens.push(info)
        }
        let last_info = tokens.last().unwrap().clone();
        if !matches!(last_info.token, Token::StmtEnd) {
            tokens.push(last_info.replaced(Token::StmtEnd));
        }
        while let Some(_) = indent_stack.pop() {
            tokens.push(last_info.replaced(Token::ScopeEnd));
        }
        Ok(tokens)
    }

    pub(super) fn next_token(&mut self) -> Option<Result<TokenInfo, LexcialError>> {
        let result = match self.next_char()? {
            '0' => self.numeric_state(numeric::State::Zero),
            c if c.is_digit(10) => self.numeric_state(numeric::State::Dec),

            '#' => self.hexcolor_state(),
            '$' => self.duration_state(),
            '\"' => self.string_state(),

            c if c.is_ascii_punctuation() && c != '_' => self.punct_state(c),
            '\n' => self.space_state(SpaceState::Indent(0)),
            ' ' | '\t' => self.space_state(SpaceState::Other),

            c if c.is_ascii_alphabetic() || c == '_' || !c.is_ascii() => {
                self.keyword_or_ident_state(c)
            }
            c => return Some(Err(self.fail(UnexpectedCharInBeginState(c)))),
        };
        Some(result)
    }
}
