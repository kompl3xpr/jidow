use super::{ast::Expr, basic::*, Parser};
use crate::grammar;
use crate::tokenizer::tokens::{
    Keyword::*,
    Punct::{self, *},
};
use crate::tokens::Token;

grammar! {expr: Expr =>
    let [int] in [x] return { x }
}

#[derive(Clone)]
#[rustfmt::skip]
pub enum Oprt {
    And, Or, Not, 
    Mul, Div, Rem, Pow,
    Add, Sub, Neg,
    Lt, Gt, Leq, Geq, Eq,
}

grammar! {add_sub_op: Oprt =>
    let [[Oprt::Add] <<.Plus | [Oprt::Sub] <<.Minus] in [op] return { op }
}
grammar! {mul_div_rem_op: Oprt =>
    let [[Oprt::Mul] <<.Asterisk | [Oprt::Div] <<.Slash | [Oprt::Rem] <<.Percent] in [op]
    return { op }
}
grammar! {neg_not_op: Oprt =>
    let [[Oprt::Neg] <<.DoubleMinus | [Oprt::Not] <<@Not] in [op]
    return{ op }
}
grammar! {log_op: Oprt =>
    let [[Oprt::And] <<@And | [Oprt::Or] <<@Or] in [op]
    return { op }
}
grammar! {cmp_op: Oprt =>
    let [[Oprt::Lt] <<.Lt | [Oprt::Gt] <<.Gt | [Oprt::Eq] <<.Eq
        | [Oprt::Leq] <<.Leq | [Oprt::Geq] <<.Geq] in [op]
    return { op }
}

grammar! {true_: Expr =>
    let [@True] in [x]
    return { Expr::True }
}

grammar! {false_: Expr =>
    let [@False] in [x]
    return { Expr::False }
}

grammar! {atom: Expr =>
    let [true_ | false_ | int | float | string | var | arr | (.LParen>> expr <<.RParen)] in [x]
    return { x }
}

grammar! {arr: Expr =>
    let [.LBrace>> maybe_elems <<.RBrace] in [items]
    return { items.reverse(); Expr::LitArr(items) }
}
grammar! {maybe_elems: Vec<Expr> =>
    let [elems | [vec![]]] in [x] return { x }
}
grammar! {elems: Vec<Expr>  =>
    let [expr & _elems] in [x xs] return { xs.push(x); xs }
}
grammar! {_elems: Vec<Expr> =>
    let [.Comma>> elems | [vec![]]] in [x] return { x }
}

#[test]
fn array() {
    use crate::TokenInfo;
    let tokens = [
        Token::Punct(LBrace),
        Token::Integer(1),
        Token::Punct(Comma),
        Token::Integer(2),
        Token::Punct(Comma),
        Token::Integer(3),
        Token::Punct(RBrace),
    ];
    let tokens: Vec<_> = tokens
        .into_iter()
        .map(|t| TokenInfo::new(t, 0, 0))
        .collect();
    assert_eq!(
        r#"Ok((LitArr([LitInt(1), LitInt(2), LitInt(3)]), []))"#,
        format!("{:?}", atom.parse(&tokens)),
    );
}
