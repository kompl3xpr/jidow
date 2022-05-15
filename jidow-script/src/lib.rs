pub const INDENT: i32 = 4;

mod error;
mod interp;
mod parser;
mod tokenizer;
pub use error::ScriptError;

use interp::Interpreter;
use parser::{error::ParseError, Parser};
pub(crate) use tokenizer::{tokens, TokenInfo, Tokenizer};

pub(crate) use parser::{ast, StatmentParser};

pub fn run_script(source: &str) -> Result<(), ScriptError> {
    let tokens = Tokenizer::new(source).try_tokenize()?;
    let (ast, rest) = StatmentParser.parse(&tokens)?;
    if !rest.is_empty() {
        return Err(ScriptError::ParseError(ParseError::FailedToParseAll));
    }
    Interpreter::new(&ast).run()?;
    Ok(())
}
