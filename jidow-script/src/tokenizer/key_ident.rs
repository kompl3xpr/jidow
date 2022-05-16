use crate::locate::Located;

use super::{
    tokens::{
        Keyword::*,
        Token::{self, *},
    },
    LexcialError, Tokenizer,
};

#[rustfmt::skip]
#[allow(non_camel_case_types)]
pub(super) enum State {
    A, B, C, D, E, F, I, L, N, O, S, T, W,
    AN, AND,
    BE,
    BR, BRE, BREA, BREAK,
    CO, CON, CONT, CONTI, CONTIN, CONTINU, CONTINUE,
    DO,
    EL, ELS, ELSE,
    FA, FAL, FALS, FALSE,
    FO, FOR, FOR_, FOR_E, FOR_EA, FOR_EAC, FOR_EACH,
    IF,
    IN,
    LE, LET,
    NO, NOT,
    OR,
    SE, SET,
    TO,
    TR, TRU, TRUE,
    WH, WHI, WHIL, WHILE,
}

impl<'src> Tokenizer<'src> {
    #[rustfmt::skip]
    pub(super) fn keyword_or_ident_state(&mut self, init: char) -> Result<Located<Token>, LexcialError> {
        let mut state = match init {
            'a' => State::A,
            'b' => State::B,
            'c' => State::C,
            'd' => State::D,
            'e' => State::E,
            'f' => State::F,
            'i' => State::I,
            'l' => State::L,
            'n' => State::N,
            'o' => State::O,
            's' => State::S,
            't' => State::T,
            'w' => State::W,
            _ => return self.ident_state(),
        };

        while let Some(chr) = self.peek_char() {
            if chr.is_whitespace() || (chr.is_ascii_punctuation() && chr != '_') {
                break;
            }

            state = match state {
                State::A => match chr { 'n' => State::AN, _ => return self.ident_state() }
                State::B => match chr { 'e' => State::BE, 'r' => State::BR, _ => return self.ident_state() }
                State::C => match chr { 'o' => State::CO, _ => return self.ident_state() }
                State::D => match chr { 'o' => State::DO, _ => return self.ident_state() }
                State::E => match chr { 'l' => State::EL, _ => return self.ident_state() }
                State::F => match chr { 'o' => State::FO, 'a' => State::FA, _ => return self.ident_state() }
                State::I => match chr { 'n' => State::IN, 'f' => State::IF, _ => return self.ident_state() }
                State::L => match chr { 'e' => State::LE, _ => return self.ident_state() }
                State::N => match chr { 'o' => State::NO, _ => return self.ident_state() }
                State::O => match chr { 'r' => State::OR, _ => return self.ident_state() }
                State::S => match chr { 'e' => State::SE, _ => return self.ident_state() }
                State::T => match chr { 'o' => State::TO, 'r' => State::TR, _ => return self.ident_state() }
                State::W => match chr { 'h' => State::WH, _ => return self.ident_state() }

                State::AN => match chr { 'd' => State::AND, _ => return self.ident_state() }
                State::AND => return self.ident_state(),

                State::BE => return self.ident_state(),

                State::BR => match chr { 'e' => State::BRE, _ => return self.ident_state() }
                State::BRE => match chr { 'a' => State::BREA, _ => return self.ident_state() }
                State::BREA => match chr { 'k' => State::BREAK, _ => return self.ident_state() }
                State::BREAK => return self.ident_state(),

                State::CO => match chr { 'n' => State::CON, _ => return self.ident_state() }
                State::CON => match chr { 't' => State::CONT, _ => return self.ident_state() }
                State::CONT => match chr { 'i' => State::CONTI, _ => return self.ident_state() }
                State::CONTI => match chr { 'n' => State::CONTIN, _ => return self.ident_state() }
                State::CONTIN => match chr { 'u' => State::CONTINU, _ => return self.ident_state() }
                State::CONTINU => match chr { 'e' => State::CONTINUE, _ => return self.ident_state() }
                State::CONTINUE => return self.ident_state(),

                State::DO => return self.ident_state(),

                State::EL => match chr { 's' => State::ELS, _ => return self.ident_state() }
                State::ELS => match chr { 'e' => State::ELSE, _ => return self.ident_state() }
                State::ELSE => return self.ident_state(),

                State::FA => match chr { 'l' => State::FAL, _ => return self.ident_state() }
                State::FAL => match chr { 's' => State::FALS, _ => return self.ident_state() }
                State::FALS => match chr { 'e' => State::FALSE, _ => return self.ident_state() }
                State::FALSE => return self.ident_state(),

                State::FO => match chr { 'r' => State::FOR, _ => return self.ident_state() }
                State::FOR => match chr { '_' => State::FOR_, _ => return self.ident_state() }
                State::FOR_ => match chr { 'e' => State::FOR_E, _ => return self.ident_state() }
                State::FOR_E => match chr { 'a' => State::FOR_EA, _ => return self.ident_state() }
                State::FOR_EA => match chr { 'c' => State::FOR_EAC, _ => return self.ident_state() }
                State::FOR_EAC => match chr { 'h' => State::FOR_EACH, _ => return self.ident_state() }
                State::FOR_EACH => return self.ident_state(),

                State::IF => return self.ident_state(),

                State::IN => return self.ident_state(),

                State::LE => match chr { 't' => State::LET, _ => return self.ident_state() }
                State::LET => return self.ident_state(),

                State::NO => match chr { 't' => State::NOT, _ => return self.ident_state() }
                State::NOT => return self.ident_state(),

                State::OR => return self.ident_state(),

                State::SE => match chr { 't' => State::SET, _ => return self.ident_state() }
                State::SET => return self.ident_state(),

                State::TO => return self.ident_state(),

                State::TR => match chr { 'u' => State::TRU, _ => return self.ident_state() }
                State::TRU => match chr { 'e' => State::TRUE, _ => return self.ident_state() }
                State::TRUE => return self.ident_state(),

                State::WH => match chr { 'i' => State::WHI, _ => return self.ident_state() }
                State::WHI => match chr { 'l' => State::WHIL, _ => return self.ident_state() }
                State::WHIL => match chr { 'e' => State::WHILE, _ => return self.ident_state() }
                State::WHILE => return self.ident_state(),
            };
            self.next_char();
        }
        match state {
            State::AND => Ok(self.success(Keyword(And))),
            State::BE => Ok(self.success(Keyword(Be))),
            State::BREAK => Ok(self.success(Keyword(Break))),
            State::CONTINUE => Ok(self.success(Keyword(Continue))),
            State::DO => Ok(self.success(Keyword(Do))),
            State::ELSE => Ok(self.success(Keyword(Else))),
            State::FALSE => Ok(self.success(Keyword(False))),
            State::FOR_EACH => Ok(self.success(Keyword(ForEach))),
            State::IF => Ok(self.success(Keyword(If))),
            State::IN => Ok(self.success(Keyword(In))),
            State::LET => Ok(self.success(Keyword(Let))),
            State::NOT => Ok(self.success(Keyword(Not))),
            State::OR => Ok(self.success(Keyword(Or))),
            State::SET => Ok(self.success(Keyword(Set))),
            State::TO => Ok(self.success(Keyword(To))),
            State::TRUE => Ok(self.success(Keyword(True))),
            State::WHILE => Ok(self.success(Keyword(While))),
            _ => self.success_then(|s| Ok(Ident(s))),
        }
    }

    pub(super) fn ident_state(&mut self) -> Result<Located<Token>, LexcialError> {
        while let Some(chr) = self.peek_char() {
            if chr.is_whitespace() || (chr.is_ascii_punctuation() && chr != '_') {
                break;
            }
            self.next_char();
        }
        self.success_then(|s| Ok(Ident(s)))
    }
}
