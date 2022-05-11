mod error;
pub mod tokens;
pub use error::LexcialError;

use self::{
    error::ErrorInfo::{self, *},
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
    pub column: usize,
}

pub struct Tokenizer<'src> {
    chars: Peekable<Chars<'src>>,
    buf: Vec<char>,
    line: usize,
    column: usize,
}

pub(super) mod ident;
pub(super) mod numeric;
pub(super) mod other;
pub(super) mod punct;

impl<'a> Tokenizer<'a> {
    pub fn new(text: &'a str) -> Self {
        Self {
            chars: text.chars().peekable(),
            buf: Vec::new(),
            line: 0,
            column: 0,
        }
    }

    pub fn tokenize_next(&mut self) -> Result<TokenInfo, LexcialError> {
        match self
            .next_char()
            .ok_or_else(|| self.fail(EmptyInBeginState))?
        {
            '0' => self.numeric_state(numeric::State::Zero),
            '+' => self.numeric_state(numeric::State::PosSign),
            '-' => self.numeric_state(numeric::State::NegSign),
            c if c.is_digit(10) => self.numeric_state(numeric::State::Int),

            '#' => self.hexcolor_state(),
            '$' => self.duration_state(),
            '\"' => self.string_state(),

            c if c.is_ascii_punctuation() => self.punct_state(c),
            c if c.is_whitespace() => self.space_state(),

            c if c.is_ascii_alphabetic() || c == '_' || !c.is_ascii() => {
                self.keyword_or_ident_state()
            }
            c => Err(self.fail(UnexpectedCharInBeginState(c))),
        }
    }

    pub(super) fn next_char(&mut self) -> Option<char> {
        self.chars.next().map(|chr| {
            self.buf.push(chr);
            match chr {
                '\n' => (self.line, self.column) = (self.line + 1, 0),
                _ => self.column += 1,
            }
            chr
        })
    }

    pub(super) fn ignore_last(&mut self) -> Option<char> {
        self.buf.pop()
    }

    pub(super) fn peak_char(&mut self) -> Option<char> {
        self.chars.peek().map(|x| *x)
    }

    pub(super) fn current_pos(&self) -> (usize, usize) {
        (self.line, self.column)
    }

    pub(super) fn ok_then<F>(&mut self, into_token: F) -> Result<TokenInfo, LexcialError>
    where
        F: FnOnce(String) -> Result<Token, ErrorInfo>,
    {
        let token = std::mem::replace(&mut self.buf, vec![]);
        into_token(token.into_iter().collect())
            .map_err(|info| self.fail(info))
            .map(|token| TokenInfo {
                line: self.line,
                column: self.column,
                token,
            })
    }

    pub(super) fn fail(&mut self, info: ErrorInfo) -> LexcialError {
        self.buf.clear();
        LexcialError {
            line: self.line,
            column: self.column,
            info,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::tokenizer::tokens::{Punct, Token};

    use super::Tokenizer;

    const EXAMPLE: &str = r#"\
let c be Screen.pixel(Cursor.position)
if c.darker_than #080808 do
    Cursor.set_position [0, 0]
else do
    left_click 2
    sleep $100ms
    key-down RETURN
    sleep $1s
    key-up RETURN

let img be Image.open "\\a.png"
let positions be Srceen.find img
for each pos in positions do
    Cursor.set_position [pos.x, 0]
    right_press
    sleep $500ms
    key ESCAPE
    right_release
\"#;

    fn check(tok: Token, src: &str) {
        let mut tkn = Tokenizer::new(src);
        assert_eq!(Ok(tok), tkn.tokenize_next().map(|x| x.token));
    }

    #[test]
    fn tokenize_numerics() {
        check(Token::Integer(-0xBadCafe), "-0XBADCAFE");
        check(Token::Integer(0b101100101), "+0b00101100101");
        check(Token::Float(-0.1234), "-0.1234");
        check(Token::Integer(0), "-0");
        check(Token::Integer(2147483647), "002147483647");
        check(Token::Integer(-2147483648), "-2147483648");
        check(Token::Float(0.0), "+0.");
    }

    #[test]
    fn tokenize_punctuation() {
        let mut tkn = Tokenizer::new("+-*/%()[].<><=>==");
        loop {
            match tkn.tokenize_next() {
                Ok(tok) => dbg!(tok),
                Err(e) => {
                    // dbg!(e);
                    break;
                }
            };
        }
        // panic!();
    }

    #[test]
    fn tokenize_string() {
        check(Token::Str(r#""""#.into()), r#""\"\"""#);
        check(Token::Str(r#"abcde\\"#.into()), r#""abcde\\""#);
    }

    #[test]
    fn tokenizer() {
        let mut tkn = Tokenizer::new("aa\naaa");
        while let Some(_) = tkn.next_char() {}
        assert_eq!((1, 3), tkn.current_pos());
    }
}
