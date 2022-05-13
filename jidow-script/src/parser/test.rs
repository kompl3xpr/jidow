use std::any::type_name;

use super::{expr::*, basic::*, Parser};
use crate::grammar;
use crate::parser::ast::{Expr, Stmt};
use crate::parser::{ParseResult, TokenStream};
use crate::tokenizer::tokens::{Punct::*, Keyword::*, Token};
use crate::tokenizer::TokenInfo;


#[test]
fn a() {
    grammar!(let_binding: Stmt =>
        let [@Let >> var << .Eq & int & stmt_end] in [x y z]
        return {
            Stmt::LetBe(Box::new(x), Box::new(y))
        });

    let tokens = [
        Token::Keyword(Let),
        Token::Ident("a".into()),
        Token::Punct(Eq),
        Token::Integer(123),
        Token::StmtEnd,
    ];
    let tokens: Vec<_> = tokens
        .into_iter()
        .map(|t| TokenInfo::new(t, 0, 0))
        .collect();
    let actual = format!("{:?}", let_binding(&tokens));
    assert_eq!(r#"Ok((LetBe(Var("a"), LitInt(123)), []))"#, actual);
}
