use super::{
    tokens::{
        Punct::*,
        Token::{self, *},
    },
    ErrorInfo::*,
    LexcialError, TokenInfo, Tokenizer,
};

impl<'src> Tokenizer<'src> {
    pub(super) fn punct_state(&mut self, init: char) -> Result<TokenInfo, LexcialError> {
        let mut state = String::from(init);
        while let Some(chr) = self.peak_char() {
            match chr {
                '=' => match state.as_str() {
                    ">" | "<" => state.push('='),
                    _ => break,
                },
                _ => break,
            }
            self.next_char();
        }

        match state.as_str() {
            "<=" => self.ok_then(|_| Ok(Punct(Leq))),
            ">=" => self.ok_then(|_| Ok(Punct(Geq))),
            "*" => self.ok_then(|_| Ok(Punct(Asterisk))),
            "/" => self.ok_then(|_| Ok(Punct(Slash))),
            "=" => self.ok_then(|_| Ok(Punct(Eq))),
            "<" => self.ok_then(|_| Ok(Punct(Lt))),
            ">" => self.ok_then(|_| Ok(Punct(Gt))),
            "(" => self.ok_then(|_| Ok(Punct(LParen))),
            ")" => self.ok_then(|_| Ok(Punct(RParen))),
            "[" => self.ok_then(|_| Ok(Punct(LBracket))),
            "]" => self.ok_then(|_| Ok(Punct(RBracket))),
            "+" => self.ok_then(|_| Ok(Punct(Plus))),
            "-" => self.ok_then(|_| Ok(Punct(Minus))),
            "%" => self.ok_then(|_| Ok(Punct(Percent))),
            "^" => self.ok_then(|_| Ok(Punct(Caret))),
            "." => self.ok_then(|_| Ok(Punct(Period))),
            _ => Err(self.fail(UnexpectedCharInPunctuationState(init))),
        }
    }
}
