#![allow(unused)]

use super::Tokenizer;
use crate::tokenizer::tokens::{Punct, Token};
use std::time::Duration;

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
    
"#;

#[test]
fn code() {
    // let mut tokenizer = Tokenizer::new("1 2 3 \n4 5 \n6 7 \n");
    // match tokenizer.try_tokenize() {
    //     Ok(vec) => println!("{:?}", vec.iter().map(|info| &info.token).collect::<Vec<&Token>>()),
    //     Err(err) => println!("Error: {:?}", err),
    // }
    // panic!();
}

fn check(tok: Token, src: &str) {
    let mut tkn = Tokenizer::new(src);
    assert_eq!(Some(Ok(tok)), tkn.next_token().map(|x| x.map(|x| x.token)));
}

#[test]
fn numerics() {
    check(Token::Integer(0xBadCafe), "0XBADCAFE");
    check(Token::Integer(0b101100101), "0b00101100101");
    check(Token::Float(0.1234), "0.1234");
    check(Token::Integer(2147483647), "002147483647");
    check(Token::Float(0.0), "0.");
}

#[test]
fn punctuation() {
    use Punct::*;
    let mut expected = [
        Plus, Minus, Asterisk, Slash, Percent, LParen, RParen, LBracket, RBracket, Period, Lt, Gt,
        Leq, Geq, Eq,
    ]
    .into_iter();
    let mut tkn = Tokenizer::new("+-*/%()[].<><=>==");
    let mut count = 0;
    while let Some(Ok(info)) = tkn.next_token() {
        match info.token {
            Token::Punct(punct) => assert_eq!(expected.next().unwrap(), punct),
            _ => panic!("Unexpected Token!"),
        }
        count += 1;
    }
    assert_eq!(15, count);
}

#[test]
fn string() {
    check(Token::Str("\"\"".into()), r#""\"\"""#);
    check(
        Token::Str("     \\           \\       ".into()),
        r#""     \\           \\       ""#,
    );
    check(Token::Str("ab\ncde\\".into()), r#""ab\ncde\\""#);
    check(Token::Str("\t自動化\t".into()), r#""\t自動化\t""#);
}

#[test]
fn indent() {
    let mut tkn = Tokenizer::new(
        "\
.            
    .     
   .     
        .         
  .      
     .       ",
    );
    while let Some(token) = tkn.next_token() {
        dbg!(token);
    }
}

#[test]
fn keyword_identifier() {
    // let mut tkn = Tokenizer::new("if in is for_each for-each in啊 __ a1a_123. _ _A_");
    // while let Some(token) = tkn.tokenize_next() {
    //     println!("{:?}", token);
    // }

    let keywords =
        "and/be/break/continue/do/else/false/for_each/if/in/let/not/or/set/to/true/while";
    let mut tkn = Tokenizer::new(keywords);
    while let Some(Ok(info)) = tkn.next_token() {
        if !matches!(info.token, Token::Keyword(_) | Token::Punct(Punct::Slash)) {
            panic!("{:?} should be a keyword!", info.token);
        }
    }
}

#[test]
fn other() {
    check(Token::HexColor(0xC0FFEE), "#c0ffee");

    check(Token::Duration(Duration::from_millis(1500)), "$1s500ms");
    check(
        Token::Duration(Duration::from_millis(500 + 60000)),
        "$1m500ms",
    );
    check(Token::Duration(Duration::from_secs(3600)), "$1h");
    check(
        Token::Duration(Duration::from_millis(1800 * 1000 + 1)),
        "$30m1ms",
    );
}
