mod ast;
mod error;
use std::marker::PhantomData;

use crate::tokenizer::{tokens::Token, TokenInfo};
use error::ParseError;

pub trait Parser: Sized {
    type Out;

    fn parse<I>(&mut self, it: &mut I) -> Result<(Self::Out), ParseError>
    where
        I: Iterator<Item = TokenInfo>;

    fn or<P: Parser>(self, other: P) -> Or<Self, P> {
        Or(self, other)
    }

    fn and<P: Parser>(self, other: P) -> And<Self, P> {
        And(self, other)
    }

    fn map<U, F: FnMut(Self::Out) -> U>(self, f: F) -> Map<Self, F> {
        Map(self, f)
    }

    fn cmb(self) -> Combinable<Self> {
        Combinable(self)
    }
}

pub struct Or<A, B>(A, B);
impl<A, B, O> Parser for Or<A, B>
where
    A: Parser<Out = O>,
    B: Parser<Out = O>,
{
    type Out = O;

    fn parse<I>(&mut self, it: &mut I) -> Result<(Self::Out), ParseError>
    where
        I: Iterator<Item = TokenInfo>,
    {
        match self.0.parse(it) {
            Ok(result) => Ok(result),
            _ => self.1.parse(it),
        }
    }
}

pub struct And<A, B>(A, B);
impl<A: Parser, B: Parser> Parser for And<A, B> {
    type Out = (A::Out, B::Out);

    fn parse<I>(&mut self, it: &mut I) -> Result<(Self::Out), ParseError>
    where
        I: Iterator<Item = TokenInfo>,
    {
        Ok((self.0.parse(it)?, self.1.parse(it)?))
    }
}

pub struct Map<T, F>(T, F);
impl<T: Parser, F, U> Parser for Map<T, F>
where
    F: FnMut(T::Out) -> U,
{
    type Out = U;
    fn parse<I>(&mut self, it: &mut I) -> Result<(Self::Out), ParseError>
    where
        I: Iterator<Item = TokenInfo>,
    {
        self.0.parse(it).map(&mut self.1)
    }
}

pub struct Combinable<P>(P);

impl<P: Parser> Parser for Combinable<P> {
    type Out = P::Out;
    fn parse<I>(&mut self, it: &mut I) -> Result<(Self::Out), ParseError>
    where
        I: Iterator<Item = TokenInfo>,
    {
        self.0.parse(it)
    }
}

impl<P: Parser, Q: Parser> std::ops::BitOr<Q> for Combinable<P> {
    type Output = Combinable<Or<P, Q>>;

    fn bitor(self, rhs: Q) -> Self::Output {
        Combinable(self.0.or(rhs))
    }
}

impl<P: Parser, Q: Parser> std::ops::BitAnd<Q> for Combinable<P> {
    type Output = Combinable<And<P, Q>>;

    fn bitand(self, rhs: Q) -> Self::Output {
        Combinable(self.0.and(rhs))
    }
}
