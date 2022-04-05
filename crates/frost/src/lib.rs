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
            32 | 9..=13 => self.next_whitespace(),
            65..=90 | 97..=122 | 95 => self.next_identifier(),
            48..=57 => self.next_number(),
            34 => self.next_string(),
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
        self.take_while(U8::is_whitespace);

        TokenType::Whitespace
    }

    fn next_identifier(&mut self) -> TokenType {
        self.take_while(U8::is_identifier);

        TokenType::Identifier
    }

    fn next_number(&mut self) -> TokenType {
        if self.this_char(U8::is_0) {
            if self.next_char(U8::is_x) {
                if self.next_box(U8::is_hex) {
                    return TokenType::Hexadecimal;
                } else {
                    return TokenType::Error;
                }
            } else if self.next_char(U8::is_b) {
                if self.next_box(U8::is_bin) {
                    return TokenType::Binary;
                } else {
                    return TokenType::Error;
                }
            } else if self.next_char(U8::is_o) {
                if self.next_box(U8::is_oct) {
                    return TokenType::Octal;
                } else {
                    return TokenType::Error;
                }
            }
        }

        if self.take_while(U8::is_digit).at_end() {
            return TokenType::Integer;
        }

        if self.this_char(U8::is_period) {
            return self.next_float();
        } else if self.this_char(U8::is_e) {
            return self.next_int_exponent();
        } else if self.this_char(U8::is_identifier) {
            return TokenType::Error;
        }

        TokenType::Integer
    }

    fn next_int_exponent(&mut self) -> TokenType {
        self.cursor += 1;

        if self.at_end() {
            return TokenType::Error;
        }

        if self.this_char(U8::is_plus) {
            self.cursor += 1;

            if self.at_end() || !self.this_char(U8::is_digit) {
                return TokenType::Error;
            }
        } else if !self.this_char(U8::is_digit) {
            return TokenType::Error;
        }

        self.take_while(U8::is_digit);

        TokenType::Integer
    }

    fn next_float(&mut self) -> TokenType {
        self.cursor += 1;

        if self.at_end() || !self.this_char(U8::is_digit) {
            return TokenType::Error;
        }

        if self.take_while(U8::is_digit).at_end() {
            return TokenType::Float;
        }

        if self.this_char(U8::is_e) {
            return self.next_float_exponent();
        } else if self.this_char(U8::is_identifier) {
            return TokenType::Error;
        }

        TokenType::Float
    }

    fn next_float_exponent(&mut self) -> TokenType {
        self.cursor += 1;

        if self.at_end() {
            return TokenType::Error;
        }

        if self.this_char(U8::is_additive) {
            self.cursor += 1;

            if self.at_end() || !self.this_char(U8::is_digit) {
                return TokenType::Error;
            }
        } else if !self.this_char(U8::is_digit) {
            return TokenType::Error;
        }

        self.take_while(U8::is_digit);

        TokenType::Float
    }

    fn next_string(&mut self) -> TokenType {
        if self.cursor + 2 < self.text.len()
            && self.next_char(U8::is_double_quote)
            && self.next_nth_char(2, U8::is_double_quote)
        {
            self.cursor += 2;

            return self.next_multiline_string();
        }

        self.next_singleline_string()
    }

    fn next_multiline_string(&mut self) -> TokenType {
        loop {
            self.cursor += 1;

            if self.cursor > self.text.len() - 3 {
                self.cursor = self.text.len();

                return TokenType::Error;
            }

            if self.this_char(U8::is_double_quote)
                && self.next_char(U8::is_double_quote)
                && self.next_nth_char(2, U8::is_double_quote)
            {
                self.cursor += 3;

                break;
            }
        }

        TokenType::MultiString
    }

    fn next_singleline_string(&mut self) -> TokenType {
        loop {
            self.cursor += 1;

            if self.cursor > self.text.len() - 2 {
                self.cursor = self.text.len();

                return TokenType::Error;
            }

            if !self.this_char(U8::is_backslash) && self.next_char(U8::is_double_quote) {
                self.cursor += 2;

                break;
            }
        }

        TokenType::SingleString
    }

    #[inline(always)]
    fn at_end(&self) -> bool {
        self.cursor == self.text.len()
    }

    #[inline(always)]
    fn this_char(&self, cond: impl Fn(&u8) -> bool) -> bool {
        cond(&self.text[self.cursor])
    }

    #[inline(always)]
    fn next_char(&self, cond: impl Fn(&u8) -> bool) -> bool {
        self.cursor + 1 < self.text.len() && cond(&self.text[self.cursor + 1])
    }

    #[inline(always)]
    fn next_nth_char(&self, n: usize, cond: impl Fn(&u8) -> bool) -> bool {
        self.cursor + n < self.text.len() && cond(&self.text[self.cursor + n])
    }

    fn next_box(&mut self, cond: impl Fn(&u8) -> bool) -> bool {
        self.cursor += 2;

        if self.at_end() || !self.this_char(&cond) {
            return false;
        }

        if self.take_while(&cond).at_end() {
            return true;
        }

        if self.this_char(U8::is_identifier) && !self.this_char(&cond) {
            return false;
        }

        true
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
        check("0", TokenType::Integer);
        check("42", TokenType::Integer);
        check("9000", TokenType::Integer);
        check("12_000", TokenType::Integer);
        check("5e3", TokenType::Integer);
        check("235e+12", TokenType::Integer);
    }

    #[test]
    fn lex_binary_literal() {
        check("0b10101010", TokenType::Binary);
        check("0b_0101_0101", TokenType::Binary);
    }

    #[test]
    fn lex_octal_literal() {
        check("0o537", TokenType::Octal);
        check("0o_265_103", TokenType::Octal);
    }

    #[test]
    fn lex_hexadecimal_literal() {
        check("0xFF", TokenType::Hexadecimal);
        check("0x00_0A", TokenType::Hexadecimal);
    }

    #[test]
    fn lex_floating_point_literal() {
        check("3.14", TokenType::Float);
        check("0.123_456", TokenType::Float);
        check("6.022e23", TokenType::Float);
        check("6.022e+23", TokenType::Float);
        check("1.602e-19", TokenType::Float);
    }

    #[test]
    fn lex_identifier() {
        check("a", TokenType::Identifier);
        check("identifier", TokenType::Identifier);
    }

    #[test]
    fn lex_whitespace() {
        check("   ", TokenType::Whitespace);
        check("  \n ", TokenType::Whitespace);
    }

    #[test]
    fn lex_symbols() {
        check("(", TokenType::LeftParen);
        check(")", TokenType::RightParen);
        check(",", TokenType::Comma);
        check(";", TokenType::Semicolon);
        check("[", TokenType::LeftBracket);
        check("]", TokenType::RightBracket);
        check("`", TokenType::Backtick);
        check("{", TokenType::LeftBrace);
        check("}", TokenType::RightBrace);
    }

    #[test]
    fn lex_singleline_string_literal() {
        check(r#""Hello!""#, TokenType::SingleString);
        check(r#""How are you?""#, TokenType::SingleString);
        check(r#""🙈🙉🙊""#, TokenType::SingleString);
        check(r#""this\n\t\"that\"""#, TokenType::SingleString);
        check(r#""\u{1F648}\u{1F649}\u{1F64A}""#, TokenType::SingleString);
    }

    #[test]
    fn lex_multiline_string_literal() {
        check(
            r#""""Triple double quotes let you
               create "multiline strings" which
               can have unescaped quotes and newlines.
               """"#,
            TokenType::MultiString,
        );

        let mut lexer = Lexer::new("12345");
        let start = std::time::Instant::now();

        for _ in 0..10000000 {
            lexer.next();
            lexer.cursor = 0;
        }

        let elapsed = start.elapsed();

        lexer.next();
        println!("New Benchmark: {:?}", elapsed.as_nanos() / 10000000);
    }
}

/*
  benchmarks:

  "12345": 27ns
  "12e34": 31ns
  "12e+3": 29ns
  "1.234": 28ns
  "1.2e3": 33ns
  "0b010": 55ns
  "0o123": 63ns
  "hello": 4ns
  "     ": 4ns
  "   \n\t": 25ns
  "\"yup\"": 28ns
  "\"\"\"yup\"\"\"": 32ns
*/
