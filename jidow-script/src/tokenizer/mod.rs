pub mod tokens;

use self::tokens::Token;
use std::io::{BufRead, BufReader, Read};

#[derive(Debug, Clone)]
pub struct TokenInfo {
    token: Token,
    line: usize,
    column: usize,
}

pub fn read_tokens(src: impl Read) -> Vec<TokenInfo> {
    let reader = BufReader::new(src);

    todo!()
}

#[cfg(test)]
mod test {

    const EXAMPLE: &str = r#"\
let c be Screen.pixel(Cursor.position)
if c.darker-than #080808 do
    Cursor.set-position [0, 0]
else do
    left-click 2 times
    sleep 100ms
    key-down RETURN
    sleep 1s
    key-up RETURN

let img be Image.open "\\a.png"
let positions be Srceen.find img
for each pos in positions do
    Cursor.set-position [pos.x, 0]
    right-press
    sleep 500ms
    key ESCAPE
    right-release
\"#;

    #[test]
    fn tokenize() {
        todo!()
    }
}
