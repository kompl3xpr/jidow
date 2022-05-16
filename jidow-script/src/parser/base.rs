use super::{ast::Expr, *};
use crate::tokenizer::tokens::*;

struct Is<F>(pub F);
impl<F: Fn(&Token) -> bool> Parse for Is<F> {
    type Output = ();
    fn parse<'a>(&mut self, tokens: Tokens<'a>, ctx: &mut Context) -> MaybeParsed<'a, ()> {
        match tokens.get(0) {
            Some(token) if self.0(token) => Some(((), &tokens[1..])),
            Some(token) => ctx.update_error(ParseError::UnexpectedToken(token.clone())),
            None => ctx.update_error(ParseError::EndWhileParsing),
        }
    }
}

struct Try<F>(pub F);
impl<O, F: Fn(&Token) -> Option<O>> Parse for Try<F> {
    type Output = O;
    fn parse<'a>(&mut self, tokens: Tokens<'a>, ctx: &mut Context) -> MaybeParsed<'a, O> {
        match tokens.get(0) {
            Some(token) => match self.0(token) {
                Some(res) => Some((res, &tokens[1..])),
                None => ctx.update_error(ParseError::UnexpectedToken(token.clone())),
            },
            None => ctx.update_error(ParseError::EndWhileParsing),
        }
    }
}

pub struct Return<T>(pub T);
impl<T: Clone> Parse for Return<T> {
    type Output = T;
    fn parse<'a>(&mut self, tokens: Tokens<'a>, _: &mut Context) -> MaybeParsed<'a, T> {
        Some((self.0.clone(), tokens))
    }
}

pub struct KeywordP(pub Keyword);
impl Parse for KeywordP {
    type Output = Keyword;
    fn parse<'a>(&mut self, tokens: Tokens<'a>, ctx: &mut Context) -> MaybeParsed<'a, Keyword> {
        let pred = |tok: &Token| match tok {
            Token::Keyword(k) if *k == self.0 => true,
            _ => false,
        };
        Is(pred).map(|_| self.0).parse(tokens, ctx)
    }
}

pub struct PunctP(pub Punct);
impl Parse for PunctP {
    type Output = Punct;
    fn parse<'a>(&mut self, tokens: Tokens<'a>, ctx: &mut Context) -> MaybeParsed<'a, Punct> {
        let pred = |tok: &Token| match tok {
            Token::Punct(p) if *p == self.0 => true,
            _ => false,
        };
        Is(pred).map(|_| self.0).parse(tokens, ctx)
    }
}

pub fn ident<'t>(tokens: Tokens<'t>, ctx: &mut Context) -> MaybeParsed<'t, String> {
    let f = |tok: &Token| match tok {
        Token::Ident(s) => Some(s.to_owned()),
        _ => None,
    };
    Try(f).parse(tokens, ctx)
}

pub fn string<'t>(tokens: Tokens<'t>, ctx: &mut Context) -> MaybeParsed<'t, Expr> {
    let f = |tok: &Token| match tok {
        Token::Str(s) => Some(Expr::LitStr(s.to_owned())),
        _ => None,
    };
    Try(f).parse(tokens, ctx)
}

pub fn scope_begin<'t>(tokens: Tokens<'t>, ctx: &mut Context) -> MaybeParsed<'t, ()> {
    Is(|x: &Token| matches!(x, Token::ScopeBegin)).parse(tokens, ctx)
}

pub fn scope_end<'t>(tokens: Tokens<'t>, ctx: &mut Context) -> MaybeParsed<'t, ()> {
    Is(|x: &Token| matches!(x, Token::ScopeEnd)).parse(tokens, ctx)
}

pub fn next_ln<'t>(tokens: Tokens<'t>, ctx: &mut Context) -> MaybeParsed<'t, ()> {
    Is(|x: &Token| matches!(x, Token::NextLn)).parse(tokens, ctx)
}

pub fn var<'t>(tokens: Tokens<'t>, ctx: &mut Context) -> MaybeParsed<'t, Expr> {
    ident.map(|s| Expr::Var(s)).parse(tokens, ctx)
}

pub fn int<'t>(tokens: Tokens<'t>, ctx: &mut Context) -> MaybeParsed<'t, Expr> {
    let f = |tok: &Token| match tok {
        Token::Integer(n) => Some(Expr::LitInt(*n)),
        _ => None,
    };
    Try(f).parse(tokens, ctx)
}

pub fn float<'t>(tokens: Tokens<'t>, ctx: &mut Context) -> MaybeParsed<'t, Expr> {
    let f = |tok: &Token| match tok {
        Token::Float(f) => Some(Expr::LitFloat(*f)),
        _ => None,
    };
    Try(f).parse(tokens, ctx)
}

pub fn hex_color<'t>(tokens: Tokens<'t>, ctx: &mut Context) -> MaybeParsed<'t, Expr> {
    let f = |tok: &Token| match tok {
        Token::HexColor(c) => Some(Expr::HexColor(*c)),
        _ => None,
    };
    Try(f).parse(tokens, ctx)
}

pub fn duration<'t>(tokens: Tokens<'t>, ctx: &mut Context) -> MaybeParsed<'t, Expr> {
    let f = |tok: &Token| match tok {
        Token::Duration(d) => Some(Expr::Duration(*d)),
        _ => None,
    };
    Try(f).parse(tokens, ctx)
}

pub fn collect<T>((x, mut xs): (T, Vec<T>)) -> Vec<T> {
    xs.push(x);
    xs
}
