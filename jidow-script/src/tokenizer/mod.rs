mod error;
pub mod tokens;
pub use error::LexcialError;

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

    pub fn tokenize_next(&mut self) -> Option<Result<TokenInfo, LexcialError>> {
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

#[cfg(test)]
mod test {
    use std::time::Duration;

    use crate::tokenizer::tokens::{Punct, Token};

    use super::Tokenizer;

    const EXAMPLE: &str = r#"
let c be Screen.pixel(Cursor.position)
if c.darker_than #080808 do
    Cursor.set_position [0, 0]
else do
    left_click 2
    sleep $100ms
    key_down RETURN
    sleep $1s
    key_up RETURN

let img be Image.open "\\a.png"
let positions be Srceen.find img
for_each pos in positions do
    Cursor.set_position [pos.x, 0]
    right_press
    sleep $500ms
    key ESCAPE
    right_release
"#;

    fn check(tok: Token, src: &str) {
        let mut tkn = Tokenizer::new(src);
        assert_eq!(
            Some(Ok(tok)),
            tkn.tokenize_next().map(|x| x.map(|x| x.token))
        );
    }

    #[test]
    fn numerics() {
        check(Token::Integer(0xBadCafe), "0XBADCAFE");
        check(Token::Integer(0b101100101), "0b00101100101");
        check(Token::Float(0.1234), "0.1234");
        check(Token::Integer(0), "0");
        check(Token::Integer(2147483647), "002147483647");
        check(Token::Float(0.0), "0.");
    }

    #[test]
    fn punctuation() {
        use Punct::*;
        let mut expected = [
            Plus, Minus, Asterisk, Slash, Percent, LParen, RParen, LBracket, RBracket, Period, Lt,
            Gt, Leq, Geq, Eq,
        ]
        .into_iter();
        let mut tkn = Tokenizer::new("+-*/%()[].<><=>==");
        let mut count = 0;
        while let Some(Ok(info)) = tkn.tokenize_next() {
            match info.token {
                Token::Punct(punct) => assert_eq!(expected.next().unwrap(), punct),
                _ => panic!("Unexpected Token!"),
            }
            count += 1;
        }
        assert_eq!(15, count);
    }

    #[test]
    fn string() {
        check(Token::Str("\"\"".into()), r#""\"\"""#);
        check(
            Token::Str("     \\           \\       ".into()),
            r#""     \\           \\       ""#,
        );
        check(Token::Str("ab\ncde\\".into()), r#""ab\ncde\\""#);
        check(Token::Str("\t自動化\t".into()), r#""\t自動化\t""#);
    }

    #[test]
    fn indent() {
        let mut tkn = Tokenizer::new(
            "\
.            
    .     
   .     
        .         
  .      
     .       ",
        );
        while let Some(token) = tkn.tokenize_next() {
            dbg!(token);
        }
    }

    #[test]
    fn keyword_identifier() {
        // let mut tkn = Tokenizer::new("if in is for_each for-each in啊 __ a1a_123. _ _A_");
        // while let Some(token) = tkn.tokenize_next() {
        //     println!("{:?}", token);
        // }

        let keywords =
            "and/be/break/continue/do/else/false/for_each/if/in/let/not/or/set/to/true/while";
        let mut tkn = Tokenizer::new(keywords);
        while let Some(Ok(info)) = tkn.tokenize_next() {
            if !matches!(info.token, Token::Keyword(_) | Token::Punct(Punct::Slash)) {
                panic!("{:?} should be a keyword!", info.token);
            }
        }
    }

    #[test]
    fn other() {
        check(Token::HexColor(0xC0FFEE), "#c0ffee");

        check(Token::Duration(Duration::from_millis(1500)), "$1s500ms");
        check(
            Token::Duration(Duration::from_millis(500 + 60000)),
            "$1m500ms",
        );
        check(Token::Duration(Duration::from_secs(3600)), "$1h");
        check(
            Token::Duration(Duration::from_millis(1800 * 1000 + 1)),
            "$30m1ms",
        );
    }

    #[test]
    fn code() {
        let mut tokenizer = Tokenizer::new(EXAMPLE);
        while let Some(result) = tokenizer.tokenize_next() {
            match result {
                Ok(info) if !matches!(info.token, Token::Space) => print!("{:?} ", info.token),
                Err(err) => panic!(),
                _ => (),
            }
        }
    }
}
