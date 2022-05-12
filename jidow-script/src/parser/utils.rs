use std::time::Duration;

use super::*;
use crate::tokenizer::tokens::*;

fn not_empty(tokens: TokenStream) -> ParseResult<()> {
    match tokens.len() > 0 {
        true => Ok(((), tokens)),
        _ => Err(ParseError::ReachesEndWhenParsing),
    }
}

#[allow(non_camel_case_types)]
struct is<F>(F);
impl<F: Fn(&Token) -> bool> Parser for is<F> {
    type Output = ();
    fn parse<'a>(&mut self, tokens: TokenStream<'a>) -> ParseResult<'a, Self::Output> {
        not_empty(tokens)?;
        match self.0(&tokens[0].token) {
            true => Ok(((), &tokens[1..])),
            false => Err(ParseError::Other),
        }
    }
}

#[allow(non_camel_case_types)]
struct try_do<F>(F);
impl<O, F: Fn(&Token) -> Option<O>> Parser for try_do<F> {
    type Output = O;
    fn parse<'a>(&mut self, tokens: TokenStream<'a>) -> ParseResult<'a, Self::Output> {
        not_empty(tokens)?;
        match self.0(&tokens[0].token) {
            Some(res) => Ok((res, &tokens[1..])),
            None => Err(ParseError::Other),
        }
    }
}

#[allow(non_camel_case_types)]
pub struct keyword(pub Keyword);
impl Parser for keyword {
    type Output = ();
    fn parse<'a>(&mut self, tokens: TokenStream<'a>) -> ParseResult<'a, Self::Output> {
        let pred = |tok: &Token| match tok {
            Token::Keyword(k) if *k == self.0 => true,
            _ => false,
        };
        is(pred).parse(tokens)
    }
}

#[allow(non_camel_case_types)]
pub struct punct(pub Punct);
impl Parser for punct {
    type Output = ();
    fn parse<'a>(&mut self, tokens: TokenStream<'a>) -> ParseResult<'a, Self::Output> {
        let pred = |tok: &Token| match tok {
            Token::Punct(p) if *p == self.0 => true,
            _ => false,
        };
        is(pred).parse(tokens)
    }
}

pub fn ident(tokens: TokenStream) -> ParseResult<String> {
    let f = |tok: &Token| match tok {
        Token::Ident(s) => Some(s.to_owned()),
        _ => None,
    };
    try_do(f).parse(tokens)
}

pub fn int(tokens: TokenStream) -> ParseResult<u32> {
    let f = |tok: &Token| match tok {
        Token::Integer(n) => Some(*n),
        _ => None,
    };
    try_do(f).parse(tokens)
}

pub fn float(tokens: TokenStream) -> ParseResult<f64> {
    let f = |tok: &Token| match tok {
        Token::Float(f) => Some(*f),
        _ => None,
    };
    try_do(f).parse(tokens)
}

pub fn scope_begin(tokens: TokenStream) -> ParseResult<()> {
    is(|x: &Token| matches!(x, Token::ScopeBegin)).parse(tokens)
}

pub fn scope_end(tokens: TokenStream) -> ParseResult<()> {
    is(|x: &Token| matches!(x, Token::ScopeEnd)).parse(tokens)
}

pub fn stmt_end(tokens: TokenStream) -> ParseResult<()> {
    is(|x: &Token| matches!(x, Token::StmtEnd)).parse(tokens)
}

pub fn hex_color(tokens: TokenStream) -> ParseResult<u32> {
    let f = |tok: &Token| match tok {
        Token::HexColor(c) => Some(*c),
        _ => None,
    };
    try_do(f).parse(tokens)
}

pub fn duration(tokens: TokenStream) -> ParseResult<Duration> {
    let f = |tok: &Token| match tok {
        Token::Duration(d) => Some(*d),
        _ => None,
    };
    try_do(f).parse(tokens)
}
