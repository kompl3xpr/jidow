use super::expr::expr;
use crate::{
    grammar,
    parser::{
        ast::{Expr, Stmt},
        base::*,
        Parser,
    },
    tokens::Keyword::*,
};

grammar! {stmt: Stmt =>
let [cond|control|let_be|set_to|for_loop|while_loop|block|expr_stmt|none]
in [x] return { x }}

grammar! {none: Stmt => let [[Stmt::None] <<next_ln] in [x] return { x }}

grammar! {control: Stmt =>
    let [[Stmt::Break] <<@Break <<next_ln  |[Stmt::Continue] <<@Continue <<next_ln]
    in [x] return { x }
}

grammar! {let_be: Stmt =>
    let [@Let>> ident & (@Be>> expr <<next_ln)] in [x y]
    return { Stmt::LetBe(x, Box::new(y)) }
}

grammar! {set_to: Stmt =>
    let [@Set>> ident & (@To>> expr <<next_ln)] in [x y]
    return { Stmt::SetTo(x, Box::new(y)) }
}

grammar! {for_loop: Stmt =>
    let [@ForEach>> ident <<@In & expr & (@Do>> next_ln>> stmt)] in [item iter body]
    return { Stmt::ForLoop { item, array: Box::new(iter), body: Box::new(body) } }
}

grammar! {while_loop: Stmt =>
    let [@While>> expr <<@Do <<next_ln & stmt] in [cond body]
    return { Stmt::WhileLoop { cond: Box::new(cond), body: Box::new(body) } }
}

grammar! {expr_stmt: Stmt =>
    let [expr <<next_ln] in [x] return { Stmt::ExprStmt(Box::new(x)) }
}

grammar! {cond: Stmt =>
    let [_cond1 & _cond2] in [x y] return {
        y.0.push(x);
        y.0.reverse();
        Stmt::Condition {
            arms: y.0,
            other: y.1.map(|x| Box::new(x))
        }
    }
}
grammar! {_cond1: (Expr, Stmt) =>
    let [@If>> expr <<@Do <<next_ln & stmt] in [x] return { x }
}
grammar! {_cond2: (Vec<(Expr, Stmt)>, Option<Stmt>) =>
    let [@Else>> _cond3 | [(vec![], None)]] in [x]
    return { x }
}
grammar! {_cond3: (Vec<(Expr, Stmt)>, Option<Stmt>) =>
    let [(_cond1 & _cond2) <m> |x y| {y.0.push(x); y}
        |(@Do>> next_ln>> stmt) <m> |x| {(vec![], Some(x))}
        ]
    in [x]
    return { x }
}

grammar! {stmts: Vec<Stmt> =>
    let [(stmt & stmts) <m> collect | [vec![]]] in [x] return { x }
}
grammar! {block: Stmt =>
    let [scope_begin>> stmts <<scope_end] in [stmts]
    return {
        stmts.reverse();
        Stmt::Block(stmts)
    }
}
