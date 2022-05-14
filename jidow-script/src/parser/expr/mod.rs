use super::{ast::Expr, base::*, Parser};
use crate::grammar;
use crate::tokenizer::tokens::{
    Keyword::*,
    Punct::{self, *},
};
use crate::tokens::Token;

mod operator;
pub use operator::*;
mod atom;
pub use atom::*;

grammar! {expr: Expr => let [cmp & may_call] in [x y] return {
    match y {
        Some(args) => Expr::Call(Box::new(x), args),
        None => x,
    }
}}
grammar! {may_call: Option<Vec<Expr>> =>
    let [(.Colon>> args) <m> |x| { x.reverse(); Some(x) }
        | [None]] in [x]
    return { x }
}
grammar! {args: Vec<Expr> => let [(cmp & args) <m> collect | [vec![]]] in [x] return { x }}

grammar! {access: Expr => let [atom & _access] in [x y] return {
    y.into_iter().rev().fold(x, |i, e|Expr::Access(Box::new(i), e))
}}
grammar! {index: Expr => let [access & _index] in [x y] return {
    y.into_iter().rev().fold(x, |i, e| Expr::Index(Box::new(i), Box::new(e)))
}}
grammar! {neg_not: Expr => let [_neg_not | index] in [x] return { x }}
grammar! {pow: Expr => let [neg_not & _pow] in [x y] return {
    y.into_iter().rev().fold(x, |i, e| Expr::Pow(Box::new(i), Box::new(e)))
}}
grammar! {mul_div_rem: Expr => let [pow & _mul_div_rem] in [x y] return {
    y.into_iter().rev().fold(x, |i, e| {
        match &e.0 {
            Oprt::Mul => Expr::Mul(Box::new(i), Box::new(e.1)),
            Oprt::Div => Expr::Div(Box::new(i), Box::new(e.1)),
            Oprt::Rem => Expr::Rem(Box::new(i), Box::new(e.1)),
            _ => unreachable!(),
        }
    })
}}
grammar! {add_sub: Expr => let [mul_div_rem & _add_sub] in [x y] return {
    y.into_iter().rev().fold(x, |i, e| {
        match &e.0 {
            Oprt::Add => Expr::Add(Box::new(i), Box::new(e.1)),
            Oprt::Sub => Expr::Sub(Box::new(i), Box::new(e.1)),
            _ => unreachable!(),
        }
    })
}}
grammar! {logical: Expr => let [add_sub & _logical] in [x y] return {
    y.into_iter().rev().fold(x, |i, e| {
        match &e.0 {
            Oprt::And => Expr::And(Box::new(i), Box::new(e.1)),
            Oprt::Or => Expr::Or(Box::new(i), Box::new(e.1)),
            _ => unreachable!(),
        }
    })
}}
grammar! {cmp: Expr => let [logical & _cmp] in [x y] return {
    y.into_iter().rev().fold(x, |i, e| {
        match &e.0 {
            Oprt::Lt => Expr::Lt(Box::new(i), Box::new(e.1)),
            Oprt::Gt => Expr::Gt(Box::new(i), Box::new(e.1)),
            Oprt::Leq => Expr::Leq(Box::new(i), Box::new(e.1)),
            Oprt::Geq => Expr::Geq(Box::new(i), Box::new(e.1)),
            Oprt::Eq => Expr::Eq(Box::new(i), Box::new(e.1)),
            _ => unreachable!(),
        }
    })
}}

grammar! {_access: Vec<String> =>
    let [(.Period >> ident & _access) <m> collect | [vec![]]]
    in [x] return { x }
}
grammar! {_index: Vec<Expr> =>
    let [(.LBracket>> expr <<.RBracket & _index) <m> collect | [vec![]]]
    in [x] return { x }
}
grammar! {_neg_not: Expr =>
    let [neg_not_op & neg_not] in [x y]
    return {
        match x {
            Oprt::Neg => Expr::Neg(Box::new(y)),
            Oprt::Not => Expr::Not(Box::new(y)),
            _ => unreachable!(),
        }
    }
}
grammar! {_pow: Vec<Expr> =>
    let [(.Caret>> neg_not & _pow) <m> collect | [vec![]]] in [x] return { x }
}
grammar! {_mul_div_rem: Vec<(Oprt, Expr)> =>
    let [(mul_div_rem_op & pow & _mul_div_rem) <m> |x y xs| { collect(((x, y), xs)) } | [vec![]]] in [x] return {x}
}
grammar! {_add_sub: Vec<(Oprt, Expr)> =>
    let [(add_sub_op & mul_div_rem & _add_sub) <m> |x y xs| { collect(((x, y), xs)) } | [vec![]]] in [x] return {x}
}
grammar! {_logical: Vec<(Oprt, Expr)> =>
    let [(log_op & add_sub & _logical) <m> |x y xs| { collect(((x, y), xs)) } | [vec![]]] in [x] return {x}
}
grammar! {_cmp: Vec<(Oprt, Expr)> =>
    let [(cmp_op & logical & _cmp) <m> |x y xs| { collect(((x, y), xs)) } | [vec![]]] in [x] return {x}
}
