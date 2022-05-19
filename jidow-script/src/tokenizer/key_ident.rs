#![allow(unused)]

use crate::locate::Located;

use super::{
    tokens::{
        Keyword::*,
        Token::{self, *},
    },
    TokenError, Tokenizer,
};

#[rustfmt::skip]
#[allow(non_camel_case_types)]
pub(super) enum State {
    A, B, C, D, E, F, I, L, N, O, R, S, T, W,
    AN, AND,
    BE,
    BR, BRE, BREA, BREAK,
    CO, CON, CONT, CONTI, CONTIN, CONTINU, CONTINUE,
    DO,
    DE, DEF, DEFI, DEFIN, DEFINE,
    EL, ELS, ELSE,
    FA, FAL, FALS, FALSE,
    FO, FOR,
    IF,
    IN,
    LE, LET,
    NO, NOT,
    OR,
    RE, RET, RETU, RETUR, RETURN,
    SE, SET,
    TO,
    TR, TRU, TRUE,
    WH, WHI, WHIL, WHILE,
}
use State::*;

macro_rules! next_state {
    ([$self: ident $state: ident $chr: ident] $($s: ident => $(!)? $($c: literal $next: ident)|*$(,)?)+) => {
        $state = match $state {
            $($s => match $chr { $($c => $next,)* _ => return $self.ident_state() })+
            _ => unreachable!(),
        };
    };
}

impl<'src> Tokenizer<'src> {
    #[rustfmt::skip]
    pub(super) fn keyword_or_ident_state(&mut self, init: char) -> Result<Located<Token>, TokenError> {
        let mut state = match init {
            'a' => A,
            'b' => B,
            'c' => C,
            'd' => D,
            'e' => E,
            'f' => F,
            'i' => I,
            'l' => L,
            'n' => N,
            'o' => O,
            'r' => R,
            's' => S,
            't' => T,
            'w' => W,
            _ => return self.ident_state(),
        };

        while let Some(chr) = self.peek_char() {
            if chr.is_whitespace() || (chr.is_ascii_punctuation() && chr != '_') {
                break;
            }
            next_state!{[self state chr]
                A => 'n' AN,           B => 'e' BE | 'r' BR,  
                C => 'o' CO,           D => 'o' DO | 'e' DE,  
                E => 'l' EL,           F => 'o' FO | 'a' FA,  
                I => 'n' IN | 'f' IF,  L => 'e' LE,  
                N => 'o' NO,           O => 'r' OR,  
                R => 'e' RE,           S => 'e' SE,  
                T => 'o' TO | 'r' TR,  W => 'h' WH,  

                AN => 'd' AND,   AND => !
                BE => !
                BR => 'e' BRE, BRE => 'a' BREA, BREA => 'k' BREAK, BREAK => !

                CO => 'n' CON, CON => 't' CONT, CONT => 'i' CONTI, CONTI => 'n' CONTIN,  
                CONTIN => 'u' CONTINU, CONTINU => 'e' CONTINUE, CONTINUE => !

                DE  => 'f' DEF, DEF  => 'i' DEFI, DEFI  => 'n' DEFIN,  
                DEFIN  => 'e' DEFINE, DEFINE  => !

                DO => !
                EL => 's' ELS, ELS => 'e' ELSE, ELSE => !
                FA => 'l' FAL, FAL => 's' FALS, FALS => 'e' FALSE, FALSE => !
                FO => 'r' FOR, FOR => !
                IF => !
                IN => !
                LE => 't' LET, LET => !
                NO => 't' NOT, NOT => !
                OR => !

                RE => 't' RET, RET => 'u' RETU, RETU => 'r' RETUR,  
                RETUR => 'n' RETURN, RETURN => !

                SE => 't' SET, SET => !
                TO => !
                TR => 'u' TRU, TRU => 'e' TRUE, TRUE => !

                WH => 'i' WHI, WHI => 'l' WHIL, WHIL => 'e' WHILE, WHILE => !
            };
            self.next_char();
        }

        match state {
            AND => Ok(self.success(Keyword(And))),
            BE => Ok(self.success(Keyword(Be))),
            BREAK => Ok(self.success(Keyword(Break))),
            CONTINUE => Ok(self.success(Keyword(Continue))),
            DEFINE => Ok(self.success(Keyword(Define))),
            DO => Ok(self.success(Keyword(Do))),
            ELSE => Ok(self.success(Keyword(Else))),
            FALSE => Ok(self.success(Keyword(False))),
            FOR => Ok(self.success(Keyword(For))),
            IF => Ok(self.success(Keyword(If))),
            IN => Ok(self.success(Keyword(In))),
            LET => Ok(self.success(Keyword(Let))),
            NOT => Ok(self.success(Keyword(Not))),
            OR => Ok(self.success(Keyword(Or))),
            RETURN => Ok(self.success(Keyword(Return))),
            SET => Ok(self.success(Keyword(Set))),
            TO => Ok(self.success(Keyword(To))),
            TRUE => Ok(self.success(Keyword(True))),
            WHILE => Ok(self.success(Keyword(While))),
            _ => self.success_then(|s| Ok(Ident(s))),
        }
    }

    pub(super) fn ident_state(&mut self) -> Result<Located<Token>, TokenError> {
        while let Some(chr) = self.peek_char() {
            if chr.is_whitespace() || (chr.is_ascii_punctuation() && chr != '_') {
                break;
            }
            self.next_char();
        }
        self.success_then(|s| Ok(Ident(s)))
    }
}
