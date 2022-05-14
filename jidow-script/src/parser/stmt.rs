use super::expr::{expr, index};
use crate::{
    grammar,
    parser::{
        ast::{Expr, Stmt},
        base::*,
        Parser,
    },
    tokens::{Keyword::*, Punct::*},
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
    let [@Let>> index & (@Be>> expr <<next_ln)] in [x y]
    return { Stmt::LetBe(Box::new(x), Box::new(y)) }
}

grammar! {set_to: Stmt =>
    let [@Set>> index & (@To>> expr <<next_ln)] in [x y]
    return { Stmt::SetTo(Box::new(x), Box::new(y)) }
}

grammar! {for_loop: Stmt =>
    let [@ForEach>> ident <<@In & expr & (@Do>> next_ln>> stmt)] in [item iter body]
    return { Stmt::ForLoop { item, iterable: Box::new(iter), body: Box::new(body) } }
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

const EXAMPLE: &str = r#"

let c be Screen.pixel: Cursor.position
if c.darker_than: #080808 do
    Cursor.set_position: {123, 456}
else do
    left_click: 2
    sleep: $100ms
    key_down: RETURN
    sleep: $1s
    key_up: RETURN


let img be Image.open: "\\a.png"
let positions be Srceen.find: img
for_each pos in positions do
    Cursor.set_position: {pos.x, 0}
    right_press:
    sleep: $500ms

    key: ESCAPE
    right_release:

let a be 1 + 2 * --3 - 4 ^ 5
if a = 0 do 
    sleep: $1s
else if a = 1 do
    sleep: $2s
else do
    sleep: $3s
"#;

#[test]
// fn example() {
//     use crate::Tokenizer;
//     let tokens = Tokenizer::new(EXAMPLE).try_tokenize().unwrap();
//     println!("{:?}", stmt.parse(&tokens));
//     panic!();
// }

fn example2() {
    use crate::Tokenizer;
    let tokens = Tokenizer::new("let a be if").try_tokenize().unwrap();
    println!("{:?}", block.parse(&tokens));
    panic!();
}
