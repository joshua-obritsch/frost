use crate::token::*;
use crate::u8::*;

pub struct Lexer<'a> {
    cursor: usize,
    text: &'a [u8],
}

impl<'a> Lexer<'a> {
    /// Creates a new lexer.
    pub fn new(text: &'a str) -> Lexer {
        Lexer {
            cursor: 0,
            text: text.as_bytes(),
        }
    }

    /// Retrieves the next token.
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

    /// Consumes the subsequent bytes in a character literal.
    fn eat_char_literal(&mut self) -> TokenType {
        loop {
            self.cursor += 1;
        }

        TokenType::CharLit
    }

    /// Consumes the subsequent bytes in a number literal.
    fn eat_number_literal(&mut self) -> TokenType {
        // Determines if current byte is '0'.
        if self.this_byte(U8::is_0) {
            // Determines if next byte is 'X' or 'x'.
            if self.next_byte(U8::is_x) {
                // Consumes subsequent hexadecimal digits.
                if self.eat_box_literal(U8::is_hex) {
                    return TokenType::HexLit;
                // Errors on invalid hexadecimal digit.
                } else {
                    return TokenType::Error;
                }
            // Determines if next byte is 'B' or 'b'.
            } else if self.next_byte(U8::is_b) {
                // Consumes subsequent binary digits.
                if self.eat_box_literal(U8::is_bin) {
                    return TokenType::BinLit;
                // Errors on invalid binary digit.
                } else {
                    return TokenType::Error;
                }
            // Determines if next byte is 'O' or 'o'.
            } else if self.next_byte(U8::is_o) {
                // Consumes subsequent octal digits.
                if self.eat_box_literal(U8::is_oct) {
                    return TokenType::OctLit;
                // Errors on invalid octal digit.
                } else {
                    return TokenType::Error;
                }
            }
        }

        // Consumes subsequent digits and determines if end of stream.
        if self.take_while(U8::is_digit).at_end() {
            return TokenType::IntLit;
        }

        // Determines if current byte is period.
        if self.this_byte(U8::is_period) {
            return self.eat_float_literal();
        // Determines if current byte is 'E' or 'e'.
        } else if self.this_byte(U8::is_e) {
            return self.eat_int_exponent();
        // Determines if current byte is identifier.
        } else if self.this_byte(U8::is_identifier) {
            return TokenType::Error;
        }

        TokenType::IntLit
    }

    /// Consumes the subsequent bytes in an integer literal exponent.
    fn eat_int_exponent(&mut self) -> TokenType {
        // Consumes byte.
        self.cursor += 1;

        // Determines if end of stream.
        if self.at_end() {
            return TokenType::Error;
        }

        // Determines if current byte is plus.
        if self.this_byte(U8::is_plus) {
            // Consumes byte.
            self.cursor += 1;

            // Determines if end of stream or current byte is not digit.
            if self.at_end() || !self.this_byte(U8::is_digit) {
                return TokenType::Error;
            }
        // Determines if current byte is not digit.
        } else if !self.this_byte(U8::is_digit) {
            return TokenType::Error;
        }

        // Consumes subsequent digits.
        self.take_while(U8::is_digit);

        TokenType::IntLit
    }

    /// Consumes the subsequent bytes in a box literal.
    ///
    /// Note: _box_ stands for **b**inary, **o**ctal or he**x**adecimal.
    fn eat_box_literal(&mut self, cond: impl Fn(&u8) -> bool) -> bool {
        // Consumes prefix.
        self.cursor += 2;

        // Determines if end of stream or byte does not meet given condition.
        if self.at_end() || !self.this_byte(&cond) {
            return false;
        }

        // Consumes subsequent bytes and determines if end of stream.
        if self.take_while(&cond).at_end() {
            return true;
        }

        // Determines if byte is identifier and does not meet given condition.
        if self.this_byte(U8::is_identifier) && !self.this_byte(&cond) {
            return false;
        }

        true
    }

    /// Consumes the subsequent bytes in a floating-point literal.
    fn eat_float_literal(&mut self) -> TokenType {
        // Consumes byte.
        self.cursor += 1;

        // Determines if end of stream or byte is not digit.
        if self.at_end() || !self.this_byte(U8::is_digit) {
            return TokenType::Error;
        }

        // Consumes subsequent digits and determines if end of stream.
        if self.take_while(U8::is_digit).at_end() {
            return TokenType::FloatLit;
        }

        // Determines if current byte is 'E' or 'e'.
        if self.this_byte(U8::is_e) {
            return self.eat_float_exponent();
        // Determines if current byte is identifier.
        } else if self.this_byte(U8::is_identifier) {
            return TokenType::Error;
        }

        TokenType::FloatLit
    }

    /// Consumes the subsequent bytes in a floating-point literal exponent.
    fn eat_float_exponent(&mut self) -> TokenType {
        // Consumes byte.
        self.cursor += 1;

        // Determines if end of stream.
        if self.at_end() {
            return TokenType::Error;
        }

        // Determines if current byte is additive.
        if self.this_byte(U8::is_additive) {
            // Consumes byte.
            self.cursor += 1;

            // Determines if end of stream or current byte is not digit.
            if self.at_end() || !self.this_byte(U8::is_digit) {
                return TokenType::Error;
            }
        // Determines if current byte is not digit.
        } else if !self.this_byte(U8::is_digit) {
            return TokenType::Error;
        }

        // Consumes subsequent digits.
        self.take_while(U8::is_digit);

        TokenType::FloatLit
    }

    /// Consumes the subsequent bytes in a string literal.
    fn eat_string_literal(&mut self) -> TokenType {
        // Ensures byte stream does not terminate prematurely and determines
        // if opening multiline string literal delimiter found.
        if self.cursor + 2 < self.text.len()
            && self.next_byte(U8::is_double_quote)
            && self.next_nth_byte(2, U8::is_double_quote)
        {
            self.cursor += 2;

            return self.eat_multiline_string_literal();
        }

        self.eat_single_line_string_literal()
    }

    /// Consumes the subsequent bytes in a single-line string literal.
    fn eat_single_line_string_literal(&mut self) -> TokenType {
        loop {
            // Consumes byte.
            self.cursor += 1;

            // Errors if byte stream terminates prematurely.
            if self.cursor > self.text.len() - 2 {
                self.cursor = self.text.len();

                return TokenType::Error;
            }

            // Consumes closing delimiter if found.
            if !self.this_byte(U8::is_backslash) && self.next_byte(U8::is_double_quote) {
                self.cursor += 2;

                break;
            }
        }

        TokenType::StrLit
    }

    /// Consumes the subsequent bytes in a multiline string literal.
    fn eat_multiline_string_literal(&mut self) -> TokenType {
        loop {
            // Consumes byte.
            self.cursor += 1;

            // Errors if byte stream terminates prematurely.
            if self.cursor > self.text.len() - 3 {
                self.cursor = self.text.len();

                return TokenType::Error;
            }

            // Consumes closing delimiter if found.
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

    /// Consumes the subsequent bytes in an identifier.
    fn eat_identifier(&mut self) -> TokenType {
        self.take_while(U8::is_identifier);

        TokenType::Ident
    }

    /// Consumes the subsequent whitespace bytes.
    fn eat_whitespace(&mut self) -> TokenType {
        self.take_while(U8::is_whitespace);

        TokenType::White
    }

    /// Determines if the cursor has reached the end of the byte stream.
    #[inline(always)]
    fn at_end(&self) -> bool {
        self.cursor == self.text.len()
    }

    /// Determines if the current byte meets the given condition.
    #[inline(always)]
    fn this_byte(&self, cond: impl Fn(&u8) -> bool) -> bool {
        cond(&self.text[self.cursor])
    }

    /// Determines if the next byte meets the given condition.
    #[inline(always)]
    fn next_byte(&self, cond: impl Fn(&u8) -> bool) -> bool {
        self.cursor + 1 < self.text.len() && cond(&self.text[self.cursor + 1])
    }

    /// Determines if the nth byte meets the given condition.
    #[inline(always)]
    fn next_nth_byte(&self, n: usize, cond: impl Fn(&u8) -> bool) -> bool {
        self.cursor + n < self.text.len() && cond(&self.text[self.cursor + n])
    }

    /// Consumes bytes given a condition.
    fn take_while(&mut self, cond: impl Fn(&u8) -> bool) -> &mut Lexer<'a> {
        loop {
            // Consumes byte.
            self.cursor += 1;

            // Determines if end of stream.
            if self.at_end() {
                return self;
            // Determines if byte does not meet given condition.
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
            TokenType::TextLit,
        );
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
}
