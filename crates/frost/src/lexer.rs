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
            32 | 9..=13 => self.eat_whitespace(),
            65..=90 | 97..=122 | 95 => self.eat_identifier(),
            48..=57 => self.eat_number_literal(),
            34 => self.eat_string_literal(),
            39 => self.eat_char_literal(),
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

    /// Consumes subsequent whitespace characters.
    fn eat_whitespace(&mut self) -> TokenType {
        self.take_while(U8::is_whitespace);

        TokenType::White
    }

    /// Consumes subsequent characters in an identifier.
    fn eat_identifier(&mut self) -> TokenType {
        self.take_while(U8::is_identifier);

        TokenType::Ident
    }

    /// Consumes subsequent characters in a number literal.
    fn eat_number_literal(&mut self) -> TokenType {
        if self.this_byte(U8::is_0) {
            if self.next_byte(U8::is_x) {
                if self.eat_box_literal(U8::is_hex) {
                    return TokenType::HexLit;
                } else {
                    return TokenType::Error;
                }
            } else if self.next_byte(U8::is_b) {
                if self.eat_box_literal(U8::is_bin) {
                    return TokenType::BinLit;
                } else {
                    return TokenType::Error;
                }
            } else if self.next_byte(U8::is_o) {
                if self.eat_box_literal(U8::is_oct) {
                    return TokenType::OctLit;
                } else {
                    return TokenType::Error;
                }
            }
        }

        if self.take_while(U8::is_digit).at_end() {
            return TokenType::IntLit;
        }

        if self.this_byte(U8::is_period) {
            return self.eat_float_literal();
        } else if self.this_byte(U8::is_e) {
            return self.eat_int_exponent();
        } else if self.this_byte(U8::is_identifier) {
            return TokenType::Error;
        }

        TokenType::IntLit
    }

    /// Consumes subsequent characters in an integer literal exponent.
    fn eat_int_exponent(&mut self) -> TokenType {
        self.cursor += 1;

        if self.at_end() {
            return TokenType::Error;
        }

        if self.this_byte(U8::is_plus) {
            self.cursor += 1;

            if self.at_end() || !self.this_byte(U8::is_digit) {
                return TokenType::Error;
            }
        } else if !self.this_byte(U8::is_digit) {
            return TokenType::Error;
        }

        self.take_while(U8::is_digit);

        TokenType::IntLit
    }

    /// Consumes subsequent characters in a floating-point literal.
    fn eat_float_literal(&mut self) -> TokenType {
        self.cursor += 1;

        if self.at_end() || !self.this_byte(U8::is_digit) {
            return TokenType::Error;
        }

        if self.take_while(U8::is_digit).at_end() {
            return TokenType::FloatLit;
        }

        if self.this_byte(U8::is_e) {
            return self.eat_float_exponent();
        } else if self.this_byte(U8::is_identifier) {
            return TokenType::Error;
        }

        TokenType::FloatLit
    }

    /// Consumes subsequent characters in a floating-point literal exponent.
    fn eat_float_exponent(&mut self) -> TokenType {
        self.cursor += 1;

        if self.at_end() {
            return TokenType::Error;
        }

        if self.this_byte(U8::is_additive) {
            self.cursor += 1;

            if self.at_end() || !self.this_byte(U8::is_digit) {
                return TokenType::Error;
            }
        } else if !self.this_byte(U8::is_digit) {
            return TokenType::Error;
        }

        self.take_while(U8::is_digit);

        TokenType::FloatLit
    }

    /// Consumes subsequent characters in a string literal.
    fn eat_string_literal(&mut self) -> TokenType {
        if self.cursor + 2 < self.text.len()
            && self.next_byte(U8::is_double_quote)
            && self.next_nth_byte(2, U8::is_double_quote)
        {
            self.cursor += 2;

            return self.eat_multiline_string_literal();
        }

        self.eat_single_line_string_literal()
    }

    /// Consumes subsequent characters in a multiline string literal.
    fn eat_multiline_string_literal(&mut self) -> TokenType {
        loop {
            self.cursor += 1;

            if self.cursor > self.text.len() - 3 {
                self.cursor = self.text.len();

                return TokenType::Error;
            }

            if self.this_byte(U8::is_double_quote)
                && self.next_byte(U8::is_double_quote)
                && self.next_nth_byte(2, U8::is_double_quote)
            {
                self.cursor += 3;

                break;
            }
        }

        TokenType::TextLit
    }

    /// Consumes subsequent characters in a single-line string literal.
    fn eat_single_line_string_literal(&mut self) -> TokenType {
        loop {
            self.cursor += 1;

            if self.cursor > self.text.len() - 2 {
                self.cursor = self.text.len();

                return TokenType::Error;
            }

            if !self.this_byte(U8::is_backslash) && self.next_byte(U8::is_double_quote) {
                self.cursor += 2;

                break;
            }
        }

        TokenType::StrLit
    }

    /// Consumes subsequent characters in a character literal.
    fn eat_char_literal(&mut self) -> TokenType {
        loop {
            self.cursor += 1;
        }

        TokenType::CharLit
    }

    /// Determines if the cursor has reached the end of the byte stream.
    #[inline(always)]
    fn at_end(&self) -> bool {
        self.cursor == self.text.len()
    }

    #[inline(always)]
    fn this_byte(&self, cond: impl Fn(&u8) -> bool) -> bool {
        cond(&self.text[self.cursor])
    }

    #[inline(always)]
    fn next_byte(&self, cond: impl Fn(&u8) -> bool) -> bool {
        self.cursor + 1 < self.text.len() && cond(&self.text[self.cursor + 1])
    }

    #[inline(always)]
    fn next_nth_byte(&self, n: usize, cond: impl Fn(&u8) -> bool) -> bool {
        self.cursor + n < self.text.len() && cond(&self.text[self.cursor + n])
    }

    /// Consumes subsequent characters in a box literal.
    ///
    /// Note: _box_ stands for **b**inary, **o**ctal or he**x**adecimal.
    fn eat_box_literal(&mut self, cond: impl Fn(&u8) -> bool) -> bool {
        self.cursor += 2;

        if self.at_end() || !self.this_byte(&cond) {
            return false;
        }

        if self.take_while(&cond).at_end() {
            return true;
        }

        if self.this_byte(U8::is_identifier) && !self.this_byte(&cond) {
            return false;
        }

        true
    }

    /// Consumes characters while a given condition is `true`.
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
        check("0", TokenType::IntLit);
        check("42", TokenType::IntLit);
        check("9000", TokenType::IntLit);
        check("12_000", TokenType::IntLit);
        check("5e3", TokenType::IntLit);
        check("235e+12", TokenType::IntLit);
    }

    #[test]
    fn lex_binary_literal() {
        check("0b10101010", TokenType::BinLit);
        check("0b_0101_0101", TokenType::BinLit);
        check("0B11110000", TokenType::BinLit);
        check("0B_0000_1111", TokenType::BinLit);
    }

    #[test]
    fn lex_octal_literal() {
        check("0o537", TokenType::OctLit);
        check("0o_265_103", TokenType::OctLit);
        check("0O123", TokenType::OctLit);
        check("0O_654_321", TokenType::OctLit);
    }

    #[test]
    fn lex_hexadecimal_literal() {
        check("0xFF", TokenType::HexLit);
        check("0x_00_0A", TokenType::HexLit);
        check("0XFF12", TokenType::HexLit);
        check("0X_A5_2E", TokenType::HexLit);
    }

    #[test]
    fn lex_floating_point_literal() {
        check("3.14", TokenType::FloatLit);
        check("0.123_456", TokenType::FloatLit);
        check("6.022e23", TokenType::FloatLit);
        check("6.022e+23", TokenType::FloatLit);
        check("1.602e-19", TokenType::FloatLit);
        check("1.602_176_634e-19", TokenType::FloatLit);
    }

    #[test]
    fn lex_identifier() {
        check("a", TokenType::Ident);
        check("hello", TokenType::Ident);
        check("Hello", TokenType::Ident);
        check("my_name", TokenType::Ident);
        check("MyName", TokenType::Ident);
        check("identifier", TokenType::Ident);
        check("hi123", TokenType::Ident);
    }

    #[test]
    fn lex_whitespace() {
        check("   ", TokenType::White);
        check("  \n ", TokenType::White);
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
        check(r#""Hello!""#, TokenType::StrLit);
        check(r#""How are you?""#, TokenType::StrLit);
        check(r#""🙈🙉🙊""#, TokenType::StrLit);
        check(r#""this\n\t\"that\"""#, TokenType::StrLit);
        check(r#""\u{1F648}\u{1F649}\u{1F64A}""#, TokenType::StrLit);
    }

    #[test]
    fn lex_multiline_string_literal() {
        check(
            r#""""Triple double quotes let you
               create "multiline strings" which
               can have unescaped quotes and newlines.
               """"#,
            TokenType::BlockStrLit,
        );
    }
}
