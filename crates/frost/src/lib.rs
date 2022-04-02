mod token;
mod u8;

use crate::token::*;
use crate::u8::*;

pub struct Lexer<'a> {
    cursor: usize,
    text: &'a [u8],
}

impl<'a> Lexer<'a> {
    pub fn new(text: &'a str) -> Lexer {
        Lexer {
            cursor: 0,
            text: text.as_bytes(),
        }
    }

    pub fn next(&mut self) -> TokenType {
        match self.text[self.cursor] {
            9..=13 | 32 => self.next_whitespace(),
            65..=90 | 97..=122 | 95 => self.next_identifier(),
            48..=57 => self.next_number(),
            40 => TokenType::LeftParen,
            41 => TokenType::RightParen,
            44 => TokenType::Comma,
            59 => TokenType::Semicolon,
            91 => TokenType::LeftBracket,
            93 => TokenType::RightBracket,
            96 => TokenType::Backtick,
            123 => TokenType::LeftBrace,
            125 => TokenType::RightBrace,
            33..=126 => todo!(),
            _ => TokenType::Error,
        }
    }

    fn next_whitespace(&mut self) -> TokenType {
        self.take_while(U8::is_white);

        TokenType::Whitespace
    }

    fn next_identifier(&mut self) -> TokenType {
        self.take_while(U8::is_ident);

        TokenType::Identifier
    }

    fn next_number(&mut self) -> TokenType {
        if self.text[self.cursor].is_0() {
            if self.peek_next(U8::is_x) {
                return self.next_box(U8::is_hex);
            } else if self.peek_next(U8::is_b) {
                return self.next_box(U8::is_bin);
            } else if self.peek_next(U8::is_o) {
                return self.next_box(U8::is_oct);
            }
        }

        if self.take_while(U8::is_digit).at_end() {
            return TokenType::IntLiteral;
        }

        let next_char = self.text[self.cursor];

        if next_char.is_period() {
            return self.next_float();
        } else if next_char.is_e() {
            return self.next_int_exponent();
        } else if next_char.is_ident() {
            return TokenType::Error;
        }

        TokenType::IntLiteral
    }

    fn next_box(&mut self, cond: impl Fn(&u8) -> bool) -> TokenType {
        self.cursor += 2;

        if self.at_end() || !cond(&self.text[self.cursor]) {
            return TokenType::Error;
        }

        if self.take_while(&cond).at_end() {
            return TokenType::IntLiteral;
        }

        let next_char = self.text[self.cursor];

        if next_char.is_ident() && !cond(&next_char) {
            return TokenType::Error;
        }

        TokenType::IntLiteral
    }

    fn next_int_exponent(&mut self) -> TokenType {
        self.cursor += 1;

        if self.at_end() {
            return TokenType::Error;
        } else if self.text[self.cursor].is_plus() {
            self.cursor += 1;

            if self.at_end() || !self.text[self.cursor].is_digit() {
                return TokenType::Error;
            }
        } else if !self.text[self.cursor].is_digit() {
            return TokenType::Error;
        }

        self.take_while(U8::is_digit);

        TokenType::IntLiteral
    }

    fn next_float(&mut self) -> TokenType {
        self.cursor += 1;

        if self.at_end() || !self.text[self.cursor].is_digit() {
            return TokenType::Error;
        }

        if self.take_while(U8::is_digit).at_end() {
            return TokenType::FloatLiteral;
        }

        let next_char = self.text[self.cursor];

        if next_char.is_e() {
            return self.next_float_exponent();
        } else if next_char.is_ident() {
            return TokenType::Error;
        }

        TokenType::FloatLiteral
    }

    fn next_float_exponent(&mut self) -> TokenType {
        self.cursor += 1;

        if self.at_end() {
            return TokenType::Error;
        } else if self.text[self.cursor].is_additive() {
            self.cursor += 1;

            if self.at_end() || !self.text[self.cursor].is_digit() {
                return TokenType::Error;
            }
        } else if !self.text[self.cursor].is_digit() {
            return TokenType::Error;
        }

        self.take_while(U8::is_digit);

        TokenType::FloatLiteral
    }

    fn at_end(&self) -> bool {
        self.cursor == self.text.len()
    }

    fn peek_next(&self, cond: impl Fn(&u8) -> bool) -> bool {
        self.cursor + 1 < self.text.len() && cond(&self.text[self.cursor + 1])
    }

    fn take_while(&mut self, cond: impl Fn(&u8) -> bool) -> &mut Lexer<'a> {
        loop {
            self.cursor += 1;

            if self.at_end() {
                return self;
            } else if !cond(&self.text[self.cursor]) {
                break;
            }
        }

        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(text: &str, token_type: TokenType) {
        let mut lexer = Lexer::new(text);

        assert_eq!(lexer.next(), token_type);
    }

    #[test]
    fn lex_integer_literal() {
        check("0", TokenType::IntLiteral);
        check("42", TokenType::IntLiteral);
        check("9000", TokenType::IntLiteral);
        check("12_000", TokenType::IntLiteral);
        check("5e3", TokenType::IntLiteral);
        check("235e+12", TokenType::IntLiteral);
        check("0b10101010", TokenType::IntLiteral);
        check("0b_0101_0101", TokenType::IntLiteral);
        check("0o537", TokenType::IntLiteral);
        check("0o_265_103", TokenType::IntLiteral);
        check("0xFF", TokenType::IntLiteral);
        check("0x00_0A", TokenType::IntLiteral);
    }

    #[test]
    fn lex_floating_point_literal() {
        check("3.14", TokenType::FloatLiteral);
        check("0.123_456", TokenType::FloatLiteral);
        check("6.022e23", TokenType::FloatLiteral);
        check("6.022e+23", TokenType::FloatLiteral);
        check("1.602e-19", TokenType::FloatLiteral);
    }

    #[test]
    fn lex_identifier() {
        check("a", TokenType::Identifier);
        check("identifier", TokenType::Identifier);
    }

    #[test]
    fn lext_whitespace() {
        check("   ", TokenType::Whitespace);
        check("  \n ", TokenType::Whitespace);
    }
}
