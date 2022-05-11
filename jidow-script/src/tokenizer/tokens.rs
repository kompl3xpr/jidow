use std::time::Duration;

#[derive(Debug, Clone)]
pub enum Token {
    NewLine,
    Space(u32),
    Ident(String),
    Integer(i32),
    Float(f64),
    HexColor(u32),
    Duration(Duration),
    Keyword(Keyword),
    Punct(Punct),
}

#[derive(Debug, Clone)]
pub enum Keyword {
    And,
    Be,
    Do,
    Else,
    False,
    ForEach,
    If,
    In,
    Let,
    Not,
    Or,
    Set,
    To,
    True,
    While,
}

#[derive(Debug, Clone)]
pub enum Punct {
    Asterisk,
    Slash,
    Eq, // =
    Lt,
    Gt,
    LParen,
    RParen,
    LBracket, // [
    RBracket,
    Plus,
    Minus,
    Leq,
    Geq,
    Percent,
    Pound, // #
    Caret,
    Period,
    Quote,
}
