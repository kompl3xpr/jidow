use super::expr;
use crate::{
    grammar,
    parser::{ast::Expr, base::*, Parser},
    tokens::{Keyword::*, Punct::*},
};

grammar! {true_: Expr => let [@True] in [x] return { Expr::True }}
grammar! {false_: Expr => let [@False] in [x] return { Expr::False }}

grammar! {not_var: Expr =>
    let [true_ | false_ | duration | hex_color
    | int | float | string | arr | (.LParen>> expr <<.RParen)] in [x]
    return { x }
}

grammar! {atom: Expr =>
    let [not_var | var] in [x]
    return { x }
}

grammar! {arr: Expr =>
    let [.LBrace>> maybe_elems <<.RBrace] in [items]
    return {
        items.reverse();
        Expr::LitArr(items)
    }
}
grammar! {maybe_elems: Vec<Expr> =>
    let [elems | [vec![]]] in [x] return { x }
}
grammar! {elems: Vec<Expr>  =>
    let [expr & _elems] in [x xs] return { collect((x, xs)) }
}
grammar! {_elems: Vec<Expr> =>
    let [.Comma>> elems | [vec![]]] in [x] return { x }
}
