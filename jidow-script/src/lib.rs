pub const INDENT: i32 = 4;

pub(crate) mod locate;
pub(crate) use locate::Located;
mod error;
mod interpreter;
mod parser;
mod tokenizer;
use interpreter::Interpreter;
pub(crate) use parser::{ast, StatmentParser};
use parser::{error::ParseError, Context, Parse};
pub(crate) use tokenizer::{tokens, Tokenizer};

pub use error::ScriptError;

pub fn run_script(source: &str) -> Result<(), ScriptError> {
    let tokens = Tokenizer::new(source).try_tokenize()?;
    let mut context = Context::new();
    let parsed = StatmentParser.parse(&tokens, &mut context);
    let (ast, rest) = match parsed {
        Some(parsed) => parsed,
        _ => return Err(context.error().unwrap().into()),
    };

    if !rest.is_empty() {
        return Err(ScriptError::ParseError(ParseError::FailedToParseAll));
    }
    Interpreter::new(&ast).run()?;
    Ok(())
}
