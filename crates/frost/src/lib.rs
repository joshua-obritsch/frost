mod u8;

use crate::u8::*;

#[derive(Debug, PartialEq)]
pub enum TokenType {
    // Single-Character Symbols
    Backslash,
    Backtick,
    Colon,
    Comma,
    Dot,
    Equals,
    LeftBrace,
    LeftBracket,
    LeftParen,
    RightBrace,
    RightBracket,
    RightParen,
    Semicolon,
    Underscore,
    VerticalPipe,

    // Double-Character Symbols
    Arrow,
    DoubleDot,

    // Custom Operator
    Operator,

    // Whitespace
    Whitespace,

    // Identifiers
    Identifier,

    // Literals
    CharLiteral,
    FloatLiteral,
    IntLiteral,
    StringLiteral,

    // Comments
    BlockComment,
    LineComment,

    // Invalid or Unexpected Character
    Error,
}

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
        loop {
            self.cursor += 1;

            if self.at_end() {
                return TokenType::Whitespace;
            }

            if !self.text[self.cursor].is_white() {
                break;
            }
        }

        TokenType::Whitespace
    }

    fn next_identifier(&mut self) -> TokenType {
        loop {
            self.cursor += 1;

            if self.at_end() {
                return TokenType::Identifier;
            }

            if !self.text[self.cursor].is_ident() {
                break;
            }
        }

        TokenType::Identifier
    }

    fn next_number(&mut self) -> TokenType {
        if self.cursor + 1 < self.text.len() {
            let next_char = self.text[self.cursor + 1];

            if next_char.is_b() {
                return self.next_bin();
            } else if next_char.is_o() {
                return self.next_oct();
            } else if next_char.is_x() {
                return self.next_hex();
            }
        }

        loop {
            self.cursor += 1;

            if self.at_end() {
                return TokenType::IntLiteral;
            }

            if !self.text[self.cursor].is_digit() {
                break;
            }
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

    fn next_bin(&mut self) -> TokenType {
        self.cursor += 2;

        if self.at_end() || !self.text[self.cursor].is_bin() {
            return TokenType::Error;
        }

        loop {
            self.cursor += 1;

            if self.at_end() {
                return TokenType::IntLiteral;
            }

            if !self.text[self.cursor].is_bin() {
                break;
            }
        }

        let next_char = self.text[self.cursor];

        if next_char.is_ident() && !next_char.is_bin() {
            return TokenType::Error;
        }

        TokenType::IntLiteral
    }

    fn next_oct(&mut self) -> TokenType {
        self.cursor += 2;

        if self.at_end() || !self.text[self.cursor].is_oct() {
            return TokenType::Error;
        }

        loop {
            self.cursor += 1;

            if self.at_end() {
                return TokenType::IntLiteral;
            }

            if !self.text[self.cursor].is_oct() {
                break;
            }
        }

        let next_char = self.text[self.cursor];

        if next_char.is_ident() && !next_char.is_oct() {
            return TokenType::Error;
        }

        TokenType::IntLiteral
    }

    fn next_hex(&mut self) -> TokenType {
        self.cursor += 2;

        if self.at_end() || !self.text[self.cursor].is_hex() {
            return TokenType::Error;
        }

        loop {
            self.cursor += 1;

            if self.at_end() {
                return TokenType::IntLiteral;
            }

            if !self.text[self.cursor].is_hex() {
                break;
            }
        }

        let next_char = self.text[self.cursor];

        if next_char.is_ident() && !next_char.is_hex() {
            return TokenType::Error;
        }

        TokenType::IntLiteral
    }

    fn next_int_exponent(&mut self) -> TokenType {
        self.cursor += 1;

        if self.at_end() || !self.text[self.cursor].is_digit() {
            return TokenType::Error;
        }

        loop {
            self.cursor += 1;

            if self.at_end() {
                return TokenType::IntLiteral;
            }

            if !self.text[self.cursor].is_digit() {
                break;
            }
        }

        TokenType::IntLiteral
    }

    fn next_float(&mut self) -> TokenType {
        self.cursor += 1;

        if self.at_end() || !self.text[self.cursor].is_digit() {
            return TokenType::Error;
        }

        loop {
            self.cursor += 1;

            if self.at_end() {
                return TokenType::FloatLiteral;
            }

            if !self.text[self.cursor].is_digit() {
                break;
            }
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

        loop {
            self.cursor += 1;

            if self.at_end() {
                return TokenType::FloatLiteral;
            }

            if !self.text[self.cursor].is_digit() {
                break;
            }
        }

        TokenType::FloatLiteral
    }

    fn at_end(&self) -> bool {
        self.cursor == self.text.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lex_identifier() {
        let mut lexer = Lexer::new("hi");

        assert_eq!(lexer.next(), TokenType::Identifier);
    }
}
