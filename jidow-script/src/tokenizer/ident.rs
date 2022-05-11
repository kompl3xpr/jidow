use super::{LexcialError, TokenInfo, Tokenizer};

pub(super) enum KeywordState {

}

impl<'src> Tokenizer<'src> {
    pub(super) fn keyword_or_ident_state(&mut self) -> Result<TokenInfo, LexcialError> {
        todo!()
    }
}
