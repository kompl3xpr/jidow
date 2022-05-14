#![allow(unused)]

pub mod ast;
mod base;
mod error;
mod expr;
mod macros;
mod stmt;
mod test;

pub use {expr::expr as ExpressionParser, stmt::stmt as StatmentParser};

use std::{
    marker::PhantomData,
    ops::{BitAnd, BitOr, BitXor, Shl},
};

use crate::tokenizer::{tokens::Token, TokenInfo};
use error::ParseError;

pub(crate) type ParseResult<'a, T> = Result<(T, &'a [TokenInfo]), ParseError>;
pub(crate) type TokenStream<'a> = &'a [TokenInfo];

pub trait Parser: Sized {
    type Output;
    fn parse<'a>(&mut self, tokens: TokenStream<'a>) -> ParseResult<'a, Self::Output>;
    fn map<U, F: FnMut(Self::Output) -> U>(self, f: F) -> Combinable<Map<Self, F>> {
        Map(self, f).c()
    }

    fn c(self) -> Combinable<Self> {
        Combinable(self)
    }
}

pub struct Or<P: Parser, Q: Parser>(P, Q);
impl<P, Q, O> Parser for Or<P, Q>
where
    P: Parser<Output = O>,
    Q: Parser<Output = O>,
{
    type Output = O;
    #[inline(always)]
    fn parse<'a>(&mut self, tokens: TokenStream<'a>) -> ParseResult<'a, Self::Output> {
        match self.0.parse(tokens) {
            Ok(result) => Ok(result),
            Err(e1) => match self.1.parse(tokens) {
                Ok(result) => Ok(result),
                Err(e2) => Err(e1.merge(e2)),
            },
        }
    }
}

pub struct And<P: Parser, Q: Parser>(P, Q);
impl<P: Parser, Q: Parser> Parser for And<P, Q> {
    type Output = (P::Output, Q::Output);
    #[inline(always)]
    fn parse<'a>(&mut self, tokens: TokenStream<'a>) -> ParseResult<'a, Self::Output> {
        let (out1, rest1) = self.0.parse(tokens)?;
        let (out2, rest2) = self.1.parse(rest1)?;
        Ok(((out1, out2), rest2))
    }
}

pub struct Then<P: Parser, Q: Parser>(P, Q);
impl<P: Parser, Q: Parser> Parser for Then<P, Q> {
    type Output = Q::Output;
    #[inline(always)]
    fn parse<'a>(&mut self, tokens: TokenStream<'a>) -> ParseResult<'a, Self::Output> {
        let (_, rest1) = self.0.parse(tokens)?;
        let (out2, rest2) = self.1.parse(rest1)?;
        Ok((out2, rest2))
    }
}

pub struct With<P: Parser, Q: Parser>(P, Q);
impl<P: Parser, Q: Parser> Parser for With<P, Q> {
    type Output = P::Output;
    #[inline(always)]
    fn parse<'a>(&mut self, tokens: TokenStream<'a>) -> ParseResult<'a, Self::Output> {
        let (out1, rest1) = self.0.parse(tokens)?;
        let (_, rest2) = self.1.parse(rest1)?;
        Ok((out1, rest2))
    }
}

pub struct Map<P: Parser, F>(P, F);
impl<P: Parser, F, U> Parser for Map<P, F>
where
    F: FnMut(P::Output) -> U,
{
    type Output = U;
    #[inline(always)]
    fn parse<'a>(&mut self, tokens: TokenStream<'a>) -> ParseResult<'a, Self::Output> {
        self.0
            .parse(tokens)
            .map(|(out, tokens)| ((self.1)(out), tokens))
    }
}

pub struct Combinable<P: Parser>(P);

impl<P: Parser> Parser for Combinable<P> {
    type Output = P::Output;
    #[inline(always)]
    fn parse<'a>(&mut self, tokens: TokenStream<'a>) -> ParseResult<'a, Self::Output> {
        self.0.parse(tokens)
    }
}

impl<P, Q, O> BitOr<Q> for Combinable<P>
where
    P: Parser<Output = O>,
    Q: Parser<Output = O>,
{
    type Output = Combinable<Or<P, Q>>;
    #[inline(always)]
    fn bitor(self, rhs: Q) -> Self::Output {
        Or(self.0, rhs).c()
    }
}

impl<P: Parser, Q: Parser> BitAnd<Q> for Combinable<P> {
    type Output = Combinable<And<P, Q>>;
    #[inline(always)]
    fn bitand(self, rhs: Q) -> Self::Output {
        And(self.0, rhs).c()
    }
}

impl<P: Parser, Q: Parser> BitXor<Q> for Combinable<P> {
    type Output = Combinable<Then<P, Q>>;
    #[inline(always)]
    fn bitxor(self, rhs: Q) -> Self::Output {
        Then(self.0, rhs).c()
    }
}

impl<P: Parser, Q: Parser> Shl<Q> for Combinable<P> {
    type Output = Combinable<With<P, Q>>;
    #[inline(always)]
    fn shl(self, rhs: Q) -> Self::Output {
        With(self.0, rhs).c()
    }
}

impl<O, F: FnMut(TokenStream) -> ParseResult<O>> Parser for F {
    type Output = O;
    #[inline(always)]
    fn parse<'a>(&mut self, tokens: TokenStream<'a>) -> ParseResult<'a, Self::Output> {
        self(tokens)
    }
}
