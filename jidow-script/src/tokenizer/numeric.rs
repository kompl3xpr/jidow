use nom::AsChar;

use crate::tokenizer::error::ErrorInfo;

use super::{tokens::Token, ErrorInfo::*, LexcialError, TokenInfo, Tokenizer};

pub(super) enum State {
    PosSign,
    NegSign,
    Zero,
    Int,
    Float,
    Hex,
    Bin,
}

impl<'src> Tokenizer<'src> {
    pub(super) fn numeric_state(&mut self, init: State) -> Result<TokenInfo, LexcialError> {
        let mut state = init;
        while let Some(c) = self.peak_char() {
            let mut error = |c| Err(self.fail(UnexpectedCharInNumericState(c)));
            state = match c {
                '.' => match state {
                    State::Int | State::Zero => State::Float,
                    _ => return error(c),
                },
                '0' => match state {
                    State::PosSign | State::NegSign => State::Zero,
                    State::Float => State::Float,
                    State::Zero => State::Int,
                    dec_bin_hex => dec_bin_hex,
                },
                '1' => match state {
                    State::Float => State::Float,
                    State::Zero | State::PosSign | State::NegSign => State::Int,
                    dec_bin_hex => dec_bin_hex,
                },
                'b' | 'B' => match state {
                    State::Zero => State::Bin,
                    State::Hex => State::Hex,
                    _ => return error(c),
                },
                'x' | 'X' => match state {
                    State::Zero => State::Hex,
                    _ => return error(c),
                },
                c if c.is_dec_digit() => match state {
                    State::Zero | State::PosSign | State::NegSign => State::Int,
                    State::Bin => return error(c),
                    dec_hex_float => dec_hex_float,
                },
                c if c.is_hex_digit() => match state {
                    State::Hex => State::Hex,
                    _ => return error(c),
                },
                c if c.is_whitespace() => break,
                c if c.is_ascii_punctuation() => break,
                c => return error(c),
            };
            self.next_char();
        }

        match state {
            State::PosSign => return self.punct_state('+'),
            State::NegSign => return self.punct_state('-'),
            State::Zero => return self.ok_then(parse_int),
            State::Int => return self.ok_then(parse_int),
            State::Float => return self.ok_then(parse_float),
            State::Hex => return self.ok_then(parse_hex),
            State::Bin => return self.ok_then(parse_bin),
        }
    }
}

fn parse_float(s: String) -> Result<Token, ErrorInfo> {
    s.trim_start_matches("0x")
        .trim_start_matches("0b")
        .parse::<f64>()
        .map(|n| Token::Float(n))
        .map_err(|_| FailedToParseFloat(s))
}

fn parse_int(s: String) -> Result<Token, ErrorInfo> {
    s.parse::<i32>()
        .map(|n| Token::Integer(n))
        .map_err(|_| FailedToParseInteger(s))
}

fn parse_hex(s: String) -> Result<Token, ErrorInfo> {
    let pos = s.trim_start_matches('-');
    let neg = pos != &s;
    let pos = pos.trim_start_matches('+');
    i32::from_str_radix(
        pos.trim_start_matches('0').trim_start_matches(['x', 'X']),
        16,
    )
    .map(|n| Token::Integer(if neg { -n } else { n }))
    .map_err(|_| FailedToParseInteger(s))
}

fn parse_bin(s: String) -> Result<Token, ErrorInfo> {
    let pos = s.trim_start_matches('-');
    let neg = pos != &s;
    let pos = pos.trim_start_matches('+');
    i32::from_str_radix(
        pos.trim_start_matches('0').trim_start_matches(['b', 'B']),
        2,
    )
    .map(|n| Token::Integer(if neg { -n } else { n }))
    .map_err(|_| FailedToParseInteger(s))
}
