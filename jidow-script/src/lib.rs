pub const INDENT: i32 = 4;

mod interp;
mod parser;
mod tokenizer;

pub use tokenizer::{
    error::{ErrorInfo, LexcialError},
    tokens, TokenInfo, Tokenizer,
};

pub use parser::{ast, ExpressionParser, Parser, StatmentParser};
