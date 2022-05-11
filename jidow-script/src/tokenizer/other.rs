use super::{ErrorInfo::*, LexcialError, TokenInfo, Tokenizer, tokens::Token};

enum StrState {
    Open,
    Close,
    Backslash,
}

impl<'src> Tokenizer<'src> {
    pub(super) fn string_state(&mut self) -> Result<TokenInfo, LexcialError> {
        self.ignore_last();
        let mut state = StrState::Open;
        while let Some(chr) = self.peak_char() {
            state = match chr {
                '\\' => match state {
                    StrState::Open => StrState::Backslash,
                    StrState::Backslash => StrState::Open,
                    StrState::Close => break,
                },
                '\"' => match state {
                    StrState::Backslash => StrState::Open,
                    StrState::Open => StrState::Close,
                    StrState::Close => break,
                },
                _ => match state {
                    StrState::Close => break,
                    _ => StrState::Open,
                }
            };
            self.next_char();
        }
        match state {
            StrState::Close => {
                self.ignore_last();
                self.ok_then(|s| Ok(Token::Str(s)))
            }
            StrState::Open => Err(self.fail(EmptyInStringState)),
            StrState::Backslash => Err(self.fail(EmptyInStringState)),
        }
    }

    pub(super) fn hexcolor_state(&mut self) -> Result<TokenInfo, LexcialError> {
        todo!()
    }

    pub(super) fn duration_state(&mut self) -> Result<TokenInfo, LexcialError> {
        todo!()
    }

    pub(super) fn space_state(&mut self) -> Result<TokenInfo, LexcialError> {
        todo!()
    }
}
