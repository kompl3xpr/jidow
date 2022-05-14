use std::time::Duration;

use super::{ast::Expr, *};
use crate::tokenizer::tokens::*;

struct Is<F>(pub F);
impl<F: Fn(&Token) -> bool> Parser for Is<F> {
    type Output = ();
    fn parse<'a>(&mut self, tokens: TokenStream<'a>) -> ParseResult<'a, Self::Output> {
        match tokens.get(0) {
            Some(info) if self.0(&info.token) => Ok(((), &tokens[1..])),
            Some(info) => Err(ParseError::UnexpectedToken(info.clone())),
            None => Err(ParseError::EndWhileParsing),
        }
    }
}

struct Try<F>(pub F);
impl<O, F: Fn(&Token) -> Option<O>> Parser for Try<F> {
    type Output = O;
    fn parse<'a>(&mut self, tokens: TokenStream<'a>) -> ParseResult<'a, Self::Output> {
        match tokens.get(0) {
            Some(info) => match self.0(&info.token) {
                Some(res) => Ok((res, &tokens[1..])),
                None => Err(ParseError::UnexpectedToken(info.clone())),
            },
            None => Err(ParseError::EndWhileParsing),
        }
    }
}

#[allow(non_camel_case_types)]
pub struct Return<T>(pub T);
impl<T: Clone> Parser for Return<T> {
    type Output = T;
    fn parse<'a>(&mut self, tokens: TokenStream<'a>) -> ParseResult<'a, Self::Output> {
        Ok((self.0.clone(), tokens))
    }
}

pub struct KeywordP(pub Keyword);
impl Parser for KeywordP {
    type Output = Keyword;
    fn parse<'a>(&mut self, tokens: TokenStream<'a>) -> ParseResult<'a, Self::Output> {
        let pred = |tok: &Token| match tok {
            Token::Keyword(k) if *k == self.0 => true,
            _ => false,
        };
        Is(pred).map(|_| self.0).parse(tokens)
    }
}

pub struct PunctP(pub Punct);
impl Parser for PunctP {
    type Output = Punct;
    fn parse<'a>(&mut self, tokens: TokenStream<'a>) -> ParseResult<'a, Self::Output> {
        let pred = |tok: &Token| match tok {
            Token::Punct(p) if *p == self.0 => true,
            _ => false,
        };
        Is(pred).map(|_| self.0).parse(tokens)
    }
}

pub fn ident(tokens: TokenStream) -> ParseResult<String> {
    let f = |tok: &Token| match tok {
        Token::Ident(s) => Some(s.to_owned()),
        _ => None,
    };
    Try(f).parse(tokens)
}

pub fn string(tokens: TokenStream) -> ParseResult<Expr> {
    let f = |tok: &Token| match tok {
        Token::Str(s) => Some(Expr::LitStr(s.to_owned())),
        _ => None,
    };
    Try(f).parse(tokens)
}

pub fn scope_begin(tokens: TokenStream) -> ParseResult<()> {
    Is(|x: &Token| matches!(x, Token::ScopeBegin)).parse(tokens)
}

pub fn scope_end(tokens: TokenStream) -> ParseResult<()> {
    Is(|x: &Token| matches!(x, Token::ScopeEnd)).parse(tokens)
}

pub fn next_ln(tokens: TokenStream) -> ParseResult<()> {
    Is(|x: &Token| matches!(x, Token::NextLn)).parse(tokens)
}

pub fn var(tokens: TokenStream) -> ParseResult<Expr> {
    ident.map(|s| Expr::Var(s)).parse(tokens)
}

pub fn int(tokens: TokenStream) -> ParseResult<Expr> {
    let f = |tok: &Token| match tok {
        Token::Integer(n) => Some(Expr::LitInt(*n)),
        _ => None,
    };
    Try(f).parse(tokens)
}

pub fn float(tokens: TokenStream) -> ParseResult<Expr> {
    let f = |tok: &Token| match tok {
        Token::Float(f) => Some(Expr::LitFloat(*f)),
        _ => None,
    };
    Try(f).parse(tokens)
}

pub fn hex_color(tokens: TokenStream) -> ParseResult<Expr> {
    let f = |tok: &Token| match tok {
        Token::HexColor(c) => Some(Expr::HexColor(*c)),
        _ => None,
    };
    Try(f).parse(tokens)
}

pub fn duration(tokens: TokenStream) -> ParseResult<Expr> {
    let f = |tok: &Token| match tok {
        Token::Duration(d) => Some(Expr::Duration(*d)),
        _ => None,
    };
    Try(f).parse(tokens)
}

pub fn collect<T>((x, mut xs): (T, Vec<T>)) -> Vec<T> {
    xs.push(x);
    xs
}
