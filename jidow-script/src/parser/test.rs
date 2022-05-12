use super::{utils::*, Parser};
use crate::parser::ast::{Expr, Stmt};
use crate::parser::{ParseResult, TokenStream};
use crate::tokenizer::tokens::{Keyword::*, Token};
use crate::tokenizer::TokenInfo;

#[test]
fn a() {
    fn let_binding(tokens: TokenStream) -> ParseResult<Stmt> {
        let mut p = keyword(Let).c() ^ ident.c() << keyword(Be) & int.c() << stmt_end;
        p.map(|(l, r)| Stmt::LetBe(Box::new(Expr::Symbol(l)), Box::new(Expr::LitInt(r))))
            .parse(tokens)
    }

    let tokens = [
        Token::Keyword(Let),
        Token::Ident("a".into()),
        Token::Keyword(Be),
        Token::Integer(123),
        Token::StmtEnd,
    ];
    let tokens: Vec<_> = tokens
        .into_iter()
        .map(|t| TokenInfo::new(t, 0, 0))
        .collect();
    let actual = format!("{:?}", let_binding(&tokens));
    assert_eq!(r#"Ok((LetBe(Symbol("a"), LitInt(123)), []))"#, actual);
}
