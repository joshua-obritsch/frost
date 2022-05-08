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

    /// Retrieves the next token in the stream.
    pub fn next(&mut self) -> TokenType {
        match self.text[self.cursor] {
            32 | 9..=13 => self.take_whitespace(),
            65..=90 | 97..=122 | 95 => self.take_identifier(),
            48..=57 => self.take_number_literal(),
            34 => self.take_string_literal(),
            39 => self.take_character_literal(),
            61 => self.take_equals_operator(),
            45 => self.take_minus_operator(),
            58 => self.take_colon_operator(),
            46 => self.take_dot_operator(),
            40 => TokenType::LeftParen,
            41 => TokenType::RightParen,
            91 => TokenType::LeftBracket,
            93 => TokenType::RightBracket,
            44 => TokenType::Comma,
            123 => TokenType::LeftBrace,
            125 => TokenType::RightBrace,
            59 => TokenType::Semicolon,
            96 => TokenType::Backtick,
            33..=126 => self.take_operator(),
            _ => TokenType::Error,
        }
    }

    /// Consumes the colon operator or a custom operator beginning with the
    /// colon symbol.
    fn take_colon_operator(&mut self) -> TokenType {
        // Consumes ':'.
        self.take_byte();

        // Returns if stream is exhausted or byte is non-symbol.
        if self.end_of_stream() || !self.this_byte().is_symbol() {
            return TokenType::Colon;
        }

        // Consumes subsequent symbols.
        self.take_while(U8::is_symbol);

        TokenType::Operator
    }

    /// Consumes the dot operator or the double dot operator.
    fn take_dot_operator(&mut self) -> TokenType {
        // Consumes '.'.
        self.take_byte();

        // Returns if stream is exhausted.
        if self.end_of_stream() {
            return TokenType::Dot;
        }

        // Consumes '.' and returns if byte is '.'.
        if self.this_byte().is_period() {
            // Consumes '.'.
            self.take_byte();

            return TokenType::DoubleDot;
        }

        TokenType::Dot
    }

    /// Consumes the equals operator or a custom operator beginning with the
    /// equals symbol.
    fn take_equals_operator(&mut self) -> TokenType {
        // Consumes '='.
        self.take_byte();

        // Returns if stream is exhausted or byte is non-symbol.
        if self.end_of_stream() || !self.this_byte().is_symbol() {
            return TokenType::Equals;
        }

        // Consumes subsequent symbols.
        self.take_while(U8::is_symbol);

        TokenType::Operator
    }

    /// Consumes the minus operator, the arrow operator or a custom operator
    /// beginning with the minus symbol.
    fn take_minus_operator(&mut self) -> TokenType {
        // Consumes '-'.
        self.take_byte();

        // Returns if stream is exhausted or byte is non-symbol.
        if self.end_of_stream() || !self.this_byte().is_symbol() {
            return TokenType::Operator;
        }

        // Consumes '>' and returns if byte is '>'.
        if self.this_byte().is_greater_than() {
            // Consumes '>'.
            self.take_byte();

            return TokenType::Arrow;
        }

        // Consumes subsequent symbols.
        self.take_while(U8::is_symbol);

        TokenType::Operator
    }

    /// Consumes a custom operator.
    fn take_operator(&mut self) -> TokenType {
        // Consumes subsequent symbols.
        self.take_while(U8::is_symbol);

        TokenType::Operator
    }

    /// Consumes a character literal.
    fn take_character_literal(&mut self) -> TokenType {
        // Consumes '\''.
        self.take_byte();

        // Errors if stream is exhausted prematurely or byte is '\''.
        if self.end_of_stream() || self.this_byte().is_single_quote() {
            return TokenType::Error;
        }

        // Consumes escape sequence if byte is '\\'.
        if self.this_byte().is_backslash() {
            // Consumes '\\'.
            self.take_byte();

            // Errors if stream is exhausted prematurely.
            if self.end_of_stream() {
                return TokenType::Error;
            }

            // Returns if byte is 'U' or 'u'.
            if self.this_byte().is_u() {
                return self.take_unicode_escape_sequence();
            }

            // Consumes byte.
            self.take_byte();

            // Errors if stream is exhausted prematurely or byte is not '\''.
            if self.end_of_stream() || !self.this_byte().is_single_quote() {
                return TokenType::Error;
            }

            return TokenType::CharLit;
        }

        // Returns if byte is UTF-8 leader byte.
        if self.this_byte().is_leader_byte() {
            return self.take_unicode_character();
        }

        // Consumes byte.
        self.take_byte();

        // Errors if stream is exhausted prematurely or byte is not '\''.
        if self.end_of_stream() || !self.this_byte().is_single_quote() {
            return TokenType::Error;
        }

        // Consumes '\''.
        self.take_byte();

        TokenType::CharLit
    }

    /// Consumes a unicode escape sequence.
    fn take_unicode_escape_sequence(&mut self) -> TokenType {
        // Consumes 'U' or 'u'.
        self.take_byte();

        // Errors if stream is exhausted prematurely or byte is not '{'.
        if self.end_of_stream() || !self.this_byte().is_left_brace() {
            return TokenType::Error;
        }

        // Consumes '{'.
        self.take_byte();

        // Errors if stream is exhausted prematurely or byte is non-hexadecimal.
        if self.end_of_stream() || !self.this_byte().is_hex() {
            return TokenType::Error;
        }

        // Restricts the number of hexadecimal digits to five.
        for _ in 0..4 {
            // Consumes hexadecimal digit.
            self.take_byte();

            // Errors if stream is exhausted prematurely.
            if self.end_of_stream() {
                return TokenType::Error;
            }

            // Breaks if closing delimiter is found.
            if self.this_byte().is_right_brace() {
                break;
            // Errors if byte is non-hexadecimal.
            } else if !self.this_byte().is_hex() {
                return TokenType::Error;
            }
        }

        // Consumes byte if byte is hexadecimal.
        if self.this_byte().is_hex() {
            // Consumes hexadecimal digit.
            self.take_byte();
        }

        // Errors if stream is exhausted prematurely or byte is not '}'.
        if self.end_of_stream() || !self.this_byte().is_right_brace() {
            return TokenType::Error;
        }

        // Consumes '}'.
        self.take_byte();

        // Errors if stream is exhausted prematurely or byte is not '\''.
        if self.end_of_stream() || !self.this_byte().is_single_quote() {
            return TokenType::Error;
        }

        // Consumes '\''.
        self.take_byte();

        TokenType::CharLit
    }

    /// Consumes a unicode character.
    fn take_unicode_character(&mut self) -> TokenType {
        // Retrieves length of unicode character from leader byte.
        let length = self.this_byte().unicode_length();

        // Consumes leader byte.
        self.take_byte();

        // Consumes trailing bytes.
        for _ in 1..length {
            // Errors if stream is exhausted prematurely or invalid byte found.
            if self.end_of_stream() || !self.this_byte().is_trailing_byte() {
                return TokenType::Error;
            }

            // Consumes trailing byte.
            self.take_byte();
        }

        // Errors if stream is exhausted prematurely or byte is not '\''.
        if self.end_of_stream() || !self.this_byte().is_single_quote() {
            return TokenType::Error;
        }

        TokenType::CharLit
    }

    /// Consumes the subsequent bytes in a number literal.
    fn take_number_literal(&mut self) -> TokenType {
        // Attempts to consume box literal if byte is '0'.
        if self.this_byte().is_0() {
            // Consumes '0'.
            self.take_byte();

            // Forgoes box literal consumption if stream is exhausted.
            if !self.end_of_stream() {
                // Consumes hexadecimal literal if byte is 'X' or 'x'.
                if self.this_byte().is_x() {
                    return self.take_hexadecimal_literal();
                // Consumes binary literal if byte is 'B' or 'b'.
                } else if self.this_byte().is_b() {
                    return self.take_binary_literal();
                // Consumes octal literal if byte is 'O' or 'o'.
                } else if self.this_byte().is_o() {
                    return self.take_octal_literal();
                }
            }

            // Releases '0'.
            self.free_byte();
        }

        // Consumes subsequent digits.
        self.take_while(U8::is_digit);

        // Consumes integer literal if stream is exhausted.
        if self.end_of_stream() {
            return TokenType::IntLit;
        // Consumes floating-point literal if byte is '.'.
        } else if self.this_byte().is_period() {
            return self.take_float_literal();
        // Consumes integer exponent if byte is 'E' or 'e'.
        } else if self.this_byte().is_e() {
            return self.take_integer_exponent();
        // Errors if byte is otherwise alphabetic.
        } else if self.this_byte().is_alpha() {
            return TokenType::Error;
        }

        TokenType::IntLit
    }

    /// Consumes the subsequent bytes in a binary literal.
    fn take_binary_literal(&mut self) -> TokenType {
        // Errors if stream is exhausted prematurely.
        if self.end_of_stream() {
            return TokenType::Error;
        }

        loop {
            // Consumes binary digit.
            self.take_byte();

            // Breaks if stream is exhausted or byte is non-binary.
            if self.end_of_stream() || !self.this_byte().is_bin() {
                break;
            }
        }

        TokenType::BinLit
    }

    /// Consumes the subsequent bytes in an octal literal.
    fn take_octal_literal(&mut self) -> TokenType {
        // Errors if stream is exhausted prematurely.
        if self.end_of_stream() {
            return TokenType::Error;
        }

        loop {
            // Consumes octal digit.
            self.take_byte();

            // Breaks if stream is exhausted or byte is non-octal.
            if self.end_of_stream() || !self.this_byte().is_oct() {
                break;
            }
        }

        TokenType::OctLit
    }

    /// Consumes the subsequent bytes in a hexadecimal literal.
    fn take_hexadecimal_literal(&mut self) -> TokenType {
        // Errors if stream is exhausted prematurely.
        if self.end_of_stream() {
            return TokenType::Error;
        }

        loop {
            // Consumes hexadecimal digit.
            self.take_byte();

            // Breaks if stream is exhausted or byte is non-hexadecimal.
            if self.end_of_stream() || !self.this_byte().is_hex() {
                break;
            }
        }

        TokenType::HexLit
    }

    /// Consumes the subsequent bytes in an integer literal exponent.
    fn take_integer_exponent(&mut self) -> TokenType {
        // Consumes 'E' or 'e'.
        self.take_byte();

        // Errors if stream is exhausted.
        if self.end_of_stream() {
            return TokenType::Error;
        // Attempts to consume optional '+'.
        } else if self.this_byte().is_plus() {
            // Consumes '+'.
            self.take_byte();

            // Errors if stream is exhausted or byte is non-digit.
            if self.end_of_stream() || !self.this_byte().is_digit() {
                return TokenType::Error;
            }
        // Errors if byte is non-digit.
        } else if !self.this_byte().is_digit() {
            return TokenType::Error;
        }

        // Consumes subsequent digits.
        self.take_while(U8::is_digit);

        TokenType::IntLit
    }

    /// Consumes the subsequent bytes in a floating-point literal.
    fn take_float_literal(&mut self) -> TokenType {
        // Consumes '.'.
        self.take_byte();

        // Errors if stream is exhausted or byte is non-digit.
        if self.end_of_stream() || !self.this_byte().is_digit() {
            return TokenType::Error;
        }

        // Consumes subsequent digits.
        self.take_while(U8::is_digit);

        // Consumes floating-point literal if stream is exhausted.
        if self.end_of_stream() {
            return TokenType::FloatLit;
        // Consumes floating-point literal exponent if byte is 'E' or 'e'.
        } else if self.this_byte().is_e() {
            return self.take_float_exponent();
        // Errors if byte is otherwise alphabetic.
        } else if self.this_byte().is_alpha() {
            return TokenType::Error;
        }

        TokenType::FloatLit
    }

    /// Consumes the subsequent bytes in a floating-point literal exponent.
    fn take_float_exponent(&mut self) -> TokenType {
        // Consumes 'E' or 'e'.
        self.take_byte();

        // Errors if stream is exhausted.
        if self.end_of_stream() {
            return TokenType::Error;
        // Attempts to consume optional '+' or '-'.
        } else if self.this_byte().is_additive() {
            // Consumes '+' or '-'.
            self.take_byte();

            // Errors if stream is exhausted or byte is non-digit.
            if self.end_of_stream() || !self.this_byte().is_digit() {
                return TokenType::Error;
            }
        // Errors if byte is non-digit.
        } else if !self.this_byte().is_digit() {
            return TokenType::Error;
        }

        // Consumes subsequent digits.
        self.take_while(U8::is_digit);

        TokenType::FloatLit
    }

    /// Consumes the subsequent bytes in a string literal.
    fn take_string_literal(&mut self) -> TokenType {
        // Consumes '"'.
        self.take_byte();

        // Errors if stream is exhausted prematurely.
        if self.end_of_stream() {
            return TokenType::Error;
        // Disambiguates opening delimiter.
        } else if self.this_byte().is_double_quote() {
            // Consumes '"'.
            self.take_byte();

            // Consumes single-line string literal.
            if self.end_of_stream() {
                return TokenType::StrLit;
            // Consumes multiline string literal.
            } else if self.this_byte().is_double_quote() {
                return self.take_multiline_string_literal();
            }

            return TokenType::StrLit;
        }

        self.take_single_line_string_literal()
    }

    /// Consumes the subsequent bytes in a single-line string literal.
    fn take_single_line_string_literal(&mut self) -> TokenType {
        loop {
            // Consumes byte.
            self.take_byte();

            // Errors if stream is exhausted prematurely.
            if self.end_of_stream() {
                return TokenType::Error;
            // Consumes escape characters.
            } else if self.this_byte().is_backslash() {
                // Consumes '\\'.
                self.take_byte();

                // Errors if stream is exhausted prematurely.
                if self.end_of_stream() {
                    return TokenType::Error;
                }
            // Breaks if closing delimiter found.
            } else if self.this_byte().is_double_quote() {
                break;
            }
        }

        TokenType::StrLit
    }

    /// Consumes the subsequent bytes in a multiline string literal.
    fn take_multiline_string_literal(&mut self) -> TokenType {
        loop {
            // Consumes '"'.
            self.take_byte();

            // Errors if stream is exhausted prematurely.
            if self.end_of_stream() {
                return TokenType::Error;
            // Breaks if closing delimiter found.
            } else if self.this_byte().is_double_quote() {
                // Consumes '"'.
                self.take_byte();

                // Errors if stream is exhausted prematurely.
                if self.end_of_stream() {
                    return TokenType::Error;
                // Breaks if closing delimiter found.
                } else if self.this_byte().is_double_quote() {
                    // Consumes '"'.
                    self.take_byte();

                    // Errors if stream is exhausted prematurely.
                    if self.end_of_stream() {
                        return TokenType::Error;
                    // Breaks if closing delimiter found.
                    } else if self.this_byte().is_double_quote() {
                        break;
                    }
                }
            }
        }

        TokenType::TextLit
    }

    /// Consumes the subsequent bytes in an identifier.
    fn take_identifier(&mut self) -> TokenType {
        self.take_while(U8::is_identifier);

        TokenType::Identifier
    }

    /// Consumes the subsequent whitespace bytes.
    fn take_whitespace(&mut self) -> TokenType {
        self.take_while(U8::is_whitespace);

        TokenType::Whitespace
    }

    /// Determines if the cursor has reached the end of the byte stream.
    #[inline(always)]
    fn end_of_stream(&self) -> bool {
        self.cursor == self.text.len()
    }

    /// Consumes byte.
    #[inline(always)]
    fn free_byte(&mut self) {
        self.cursor -= 1;
    }

    /// Consumes byte.
    #[inline(always)]
    fn take_byte(&mut self) {
        self.cursor += 1;
    }

    /// Determines if the current byte meets the given condition.
    #[inline(always)]
    fn this_byte(&self) -> u8 {
        self.text[self.cursor]
    }

    /// Consumes bytes given a condition.
    fn take_while(&mut self, cond: impl Fn(&u8) -> bool) -> &mut Lexer<'a> {
        loop {
            // Consumes byte.
            self.take_byte();

            // Breaks if stream is exhausted or condition is not met.
            if self.end_of_stream() || !cond(&self.this_byte()) {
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
    fn lex_single_character_symbols() {
        check("`", TokenType::Backtick);
        check(":", TokenType::Colon);
        check(",", TokenType::Comma);
        check(".", TokenType::Dot);
        check("=", TokenType::Equals);
        check("{", TokenType::LeftBrace);
        check("[", TokenType::LeftBracket);
        check("(", TokenType::LeftParen);
        check("}", TokenType::RightBrace);
        check("]", TokenType::RightBracket);
        check(")", TokenType::RightParen);
        check(";", TokenType::Semicolon);
    }

    #[test]
    fn lex_double_character_symbols() {
        check("->", TokenType::Arrow);
        check("..", TokenType::DoubleDot);
    }

    #[test]
    fn lex_single_character_operators() {
        check("!", TokenType::Operator);
        check("#", TokenType::Operator);
        check("$", TokenType::Operator);
        check("%", TokenType::Operator);
        check("&", TokenType::Operator);
        check("*", TokenType::Operator);
        check("+", TokenType::Operator);
        check("-", TokenType::Operator);
        check("/", TokenType::Operator);
        check("<", TokenType::Operator);
        check(">", TokenType::Operator);
        check("?", TokenType::Operator);
        check("@", TokenType::Operator);
        check("\\", TokenType::Operator);
        check("^", TokenType::Operator);
        check("|", TokenType::Operator);
        check("~", TokenType::Operator);
    }

    #[test]
    fn lex_double_character_operators() {
        check("|>", TokenType::Operator);
        check("<|", TokenType::Operator);
        check(":>", TokenType::Operator);
        check("<:", TokenType::Operator);
    }

    #[test]
    fn lex_character_literal() {
        check(r#"'a'"#, TokenType::CharLit);
        check(r#"'0'"#, TokenType::CharLit);
        check(r#"'Z'"#, TokenType::CharLit);
        check(r#"'"'"#, TokenType::CharLit);
        check(r#"'Σ'"#, TokenType::CharLit);
        check(r#"'🙈'"#, TokenType::CharLit);
        check(r#"'\t'"#, TokenType::CharLit);
        check(r#"'\"'"#, TokenType::CharLit);
        check(r#"'\''"#, TokenType::CharLit);
        check(r#"'\u{1F648}'"#, TokenType::CharLit);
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
        check("a", TokenType::Identifier);
        check("hello", TokenType::Identifier);
        check("Hello", TokenType::Identifier);
        check("my_name", TokenType::Identifier);
        check("MyName", TokenType::Identifier);
        check("identifier", TokenType::Identifier);
        check("hi123", TokenType::Identifier);
    }

    #[test]
    fn lex_whitespace() {
        check("   ", TokenType::Whitespace);
        check("  \n ", TokenType::Whitespace);
    }
}
