use crate::error::*;
use crate::token::*;
use crate::u8::*;

/// A lexer for the Frost programming language.
pub struct Lexer<'a> {
    pub cursor: usize,
    pub line_number: usize,
    pub text: &'a [u8],
    pub text_start: usize,
    pub tokens: Vec<Token<'a>>,
}

impl<'a> Lexer<'a> {
    /// Creates a new lexer.
    pub fn new(text: &'a str) -> Lexer {
        Lexer {
            cursor: 0,
            line_number: 1,
            text: text.as_bytes(),
            text_start: 0,
            tokens: Vec::new(),
        }
    }

    /// Scans the entire byte stream.
    pub fn scan(&mut self) -> Result<(), LexicalError<'a>> {
        loop {
            // Breaks if stream is exhausted.
            if self.end_of_stream() {
                break;
            }

            // Stores current cursor position in stream marking start of token.
            self.text_start = self.cursor;

            // Handles next token type in stream.
            match self.next_token_type() {
                Ok(token_type) => {
                    // Stores current cursor position in stream marking end of token.
                    let text_end = self.cursor;

                    // Stores reference to token text.
                    let text = &self.text[self.text_start..text_end];

                    // Adds token to vector.
                    self.tokens.push(Token {
                        text,
                        text_start: self.text_start,
                        type_: token_type,
                    });
                }
                Err(error_type) => return Err(self.take_error(error_type, self.text_start)),
            }
        }

        Ok(())
    }

    /// Retrieves the next token type in the stream.
    fn next_token_type(&mut self) -> Result<TokenType, ErrorType<'a>> {
        match self.text[self.cursor] {
            32 | 9..=13 => self.take_whitespace(),
            65..=90 => self.take_uppercase_identifier(),
            97..=122 => self.take_lowercase_identifier(),
            48..=57 => self.take_number_literal(),
            34 => self.take_string_literal(),
            39 => self.take_character_literal(),
            61 => self.take_equals_operator(),
            45 => self.take_minus_operator(),
            58 => self.take_colon_operator(),
            46 => self.take_dot_operator(),
            123 => self.take_multiline_comment(),
            124 => self.take_vertical_bar(),
            40 => Ok(TokenType::LeftParenthesis),
            41 => Ok(TokenType::RightParenthesis),
            44 => Ok(TokenType::Comma),
            91 => Ok(TokenType::LeftBracket),
            92 => Ok(TokenType::Backslash),
            93 => Ok(TokenType::RightBracket),
            95 => Ok(TokenType::Underscore),
            125 => Ok(TokenType::RightBrace),
            96 => Err(ErrorType::UnexpectedCharacter),
            32..=126 => self.take_operator(),
            _ => Err(ErrorType::TODO),
        }
    }

    fn take_error(&mut self, error_type: ErrorType<'a>, start_pos: usize) -> LexicalError<'a> {
        let mut line_start_pos = self.cursor;

        if line_start_pos > 0 {
            line_start_pos -= 1;
        }

        loop {
            if line_start_pos == 0 {
                if self.text[line_start_pos].is_line_feed() {
                    line_start_pos += 1;
                }

                break;
            }

            if self.text[line_start_pos].is_line_feed() {
                line_start_pos += 1;

                break;
            }

            line_start_pos -= 1;
        }

        let mut line_end_pos = self.cursor;

        loop {
            if line_end_pos == self.text.len() {
                break;
            }

            if self.text[line_end_pos].is_line_feed() {
                break;
            }

            line_end_pos += 1;
        }

        LexicalError {
            error_type,
            line_number: self.line_number,
            line_text: &self.text[line_start_pos..line_end_pos],
            token_start: start_pos - line_start_pos,
            token_end: self.cursor - line_start_pos,
        }
    }

    /// Consumes the trailing bytes of a binary literal.
    fn take_binary_literal(&mut self) -> Result<TokenType, ErrorType<'a>> {
        // Consumes 'B' or 'b'.
        self.take_byte();

        // Errors if stream is exhausted or byte is non-binary.
        if self.end_of_stream() || !self.this_byte().is_binary() {
            return Err(ErrorType::TODO);
        }

        loop {
            // Consumes binary digit.
            self.take_byte();

            // Breaks if stream is exhausted.
            if self.end_of_stream() {
                break;
            }

            // Errors if byte is invalid binary digit.
            if self.this_byte().is_identifier_tail() && !self.this_byte().is_binary() {
                return Err(ErrorType::TODO);
            }

            // Breaks if byte is non-binary.
            if !self.this_byte().is_binary() {
                break;
            }
        }

        Ok(TokenType::BinaryLiteral)
    }

    /// Consumes a multiline comment.
    fn take_multiline_comment(&mut self) -> Result<TokenType, ErrorType<'a>> {
        // Consumes '{'
        self.take_byte();

        // Ejects if stream is exhausted or byte is not '-'.
        if self.end_of_stream() || !self.this_byte().is_minus() {
            return Ok(TokenType::LeftBrace);
        }

        // Defines a counter for nested comments.
        let mut counter = 0;

        loop {
            // Consumes byte.
            self.take_byte();

            // Errors if stream is exhausted.
            if self.end_of_stream() {
                return Err(ErrorType::EndlessComment);
            }

            // Handles case where byte is '{'.
            if self.this_byte().is_left_brace() {
                // Consumes '{'.
                self.take_byte();

                // Errors if stream is exhausted.
                if self.end_of_stream() {
                    return Err(ErrorType::EndlessComment);
                }

                // Continues if byte is '-'.
                if self.this_byte().is_minus() {
                    // Increments counter
                    counter += 1;

                    continue;
                }
            }

            // Handles case where byte is '-'.
            if self.this_byte().is_minus() {
                // Consumes '-'.
                self.take_byte();

                // Errors if stream is exhausted.
                if self.end_of_stream() {
                    return Err(ErrorType::EndlessComment);
                }

                // Handles case where byte is '}'.
                if self.this_byte().is_right_brace() {
                    // Breaks if counter is 0.
                    if counter == 0 {
                        // Consumes '}'.
                        self.take_byte();

                        break;
                    }

                    // Decrements counter
                    counter -= 1;
                }
            }
        }

        Ok(TokenType::MultilineComment)
    }

    /// Consumes a character literal.
    fn take_character_literal(&mut self) -> Result<TokenType, ErrorType<'a>> {
        // Consumes '\''.
        self.take_byte();

        // Errors if stream is exhausted or byte is '\''.
        if self.end_of_stream() || self.this_byte().is_single_quote() {
            return Err(ErrorType::MissingSingleQuote);
        }

        // Handles case where byte is '\\'.
        if self.this_byte().is_backslash() {
            // Consumes '\\'.
            self.take_byte();

            // Errors if stream is exhausted.
            if self.end_of_stream() {
                return Err(ErrorType::UnknownEscape);
            }

            // Consumes unicode escape sequence if byte is 'U' or 'u'.
            if self.this_byte().is_u() {
                return self.take_unicode_escape_sequence();
            }

            // Errors if byte is non-escape character.
            if !self.this_byte().is_escape_character() {
                return Err(ErrorType::UnknownEscape);
            }

            // Consumes byte.
            self.take_byte();

            // Errors if stream is exhausted or byte is not '\''.
            if self.end_of_stream() || !self.this_byte().is_single_quote() {
                return Err(ErrorType::MissingSingleQuote);
            }

            return Ok(TokenType::CharacterLiteral);
        }

        // Consumes unicode character if byte is UTF-8 leader byte.
        if self.this_byte().is_leader_byte() {
            return self.take_unicode_character();
        }

        // Consumes byte.
        self.take_byte();

        // Errors if stream is exhausted.
        if self.end_of_stream() {
            return Err(ErrorType::MissingSingleQuote);
        }

        // Errors if byte is not '\''.
        if !self.this_byte().is_single_quote() {
            // Consumes byte.
            self.take_byte();

            return Err(ErrorType::MissingSingleQuote);
        }

        // Consumes '\''.
        self.take_byte();

        Ok(TokenType::CharacterLiteral)
    }

    /// Consumes the colon operator or a custom operator beginning with the
    /// colon symbol.
    fn take_colon_operator(&mut self) -> Result<TokenType, ErrorType<'a>> {
        // Consumes ':'.
        self.take_byte();

        // Ejects if stream is exhausted or byte is non-operative symbol.
        if self.end_of_stream() || !self.this_byte().is_operative() {
            return Ok(TokenType::Colon);
        }

        // Consumes subsequent operative symbols.
        self.take_while(U8::is_operative);

        Ok(TokenType::CustomOperator)
    }

    /// Consumes the dot operator or the double dot operator.
    fn take_dot_operator(&mut self) -> Result<TokenType, ErrorType<'a>> {
        // Consumes '.'.
        self.take_byte();

        // Ejects if stream is exhausted.
        if self.end_of_stream() {
            return Ok(TokenType::Period);
        }

        // Ejects if byte is '.'.
        if self.this_byte().is_period() {
            // Consumes '.'.
            self.take_byte();

            return Ok(TokenType::Ellipsis);
        }

        Ok(TokenType::Period)
    }

    /// Consumes the equals operator or a custom operator beginning with the
    /// equals symbol.
    fn take_equals_operator(&mut self) -> Result<TokenType, ErrorType<'a>> {
        // Consumes '='.
        self.take_byte();

        // Ejects if stream is exhausted or byte is non-operative symbol.
        if self.end_of_stream() || !self.this_byte().is_operative() {
            return Ok(TokenType::EqualsSign);
        }

        // Consumes subsequent operative symbols.
        self.take_while(U8::is_operative);

        Ok(TokenType::CustomOperator)
    }

    /// Consumes a floating-point literal exponent.
    fn take_float_exponent(&mut self) -> Result<TokenType, ErrorType<'a>> {
        // Consumes 'E' or 'e'.
        self.take_byte();

        // Errors if stream is exhausted.
        if self.end_of_stream() {
            return Err(ErrorType::TODO);
        }

        // Handles case where byte is '+' or '-'.
        if self.this_byte().is_additive() {
            // Consumes '+' or '-'.
            self.take_byte();

            // Errors if stream is exhausted
            if self.end_of_stream() {
                return Err(ErrorType::TODO);
            }
        }

        // Errors if byte is non-digit.
        if !self.this_byte().is_digit() {
            return Err(ErrorType::TODO);
        }

        // Consumes subsequent digits.
        self.take_while(U8::is_digit);

        Ok(TokenType::FloatingPointLiteral)
    }

    /// Consumes a floating-point literal.
    fn take_float_literal(&mut self) -> Result<TokenType, ErrorType<'a>> {
        // Consumes '.'.
        self.take_byte();

        // Errors if stream is exhausted or byte is non-digit.
        if self.end_of_stream() || !self.this_byte().is_digit() {
            // Releases '.'.
            self.free_byte();

            return Err(ErrorType::WeirdNumber(
                &self.text[self.text_start..self.cursor],
            ));
        }

        // Consumes subsequent digits.
        self.take_while(U8::is_digit);

        // Ejects if stream is exhausted.
        if self.end_of_stream() {
            return Ok(TokenType::FloatingPointLiteral);
        }

        // Consumes floating-point literal exponent if byte is 'E' or 'e'.
        if self.this_byte().is_e() {
            return self.take_float_exponent();
        }

        // Errors if byte is alphabetic.
        if self.this_byte().is_alphabetic() {
            return Err(ErrorType::TODO);
        }

        Ok(TokenType::FloatingPointLiteral)
    }

    /// Consumes a hexadecimal literal.
    fn take_hexadecimal_literal(&mut self) -> Result<TokenType, ErrorType<'a>> {
        // Consumes 'X' or 'x'.
        self.take_byte();

        // Errors if stream is exhausted or byte is non-hexadecimal.
        if self.end_of_stream() || !self.this_byte().is_hexadecimal() {
            return Err(ErrorType::TODO);
        }

        loop {
            // Consumes hexadecimal digit.
            self.take_byte();

            // Breaks if stream is exhausted.
            if self.end_of_stream() {
                break;
            }

            // Errors if byte is invalid hexadecimal.
            if self.this_byte().is_identifier_tail() && !self.this_byte().is_hexadecimal() {
                return Err(ErrorType::TODO);
            }

            // Breaks if byte is non-hexadecimal.
            if !self.this_byte().is_hexadecimal() {
                break;
            }
        }

        Ok(TokenType::HexadecimalLiteral)
    }

    /// Consumes an integer literal exponent.
    fn take_integer_exponent(&mut self) -> Result<TokenType, ErrorType<'a>> {
        // Consumes 'E' or 'e'.
        self.take_byte();

        // Errors if stream is exhausted.
        if self.end_of_stream() {
            return Err(ErrorType::TODO);
        }

        // Handles case where byte is '+'.
        if self.this_byte().is_plus() {
            // Consumes '+'.
            self.take_byte();

            // Errors if stream is exhausted
            if self.end_of_stream() {
                return Err(ErrorType::TODO);
            }
        }

        // Errors if byte is non-digit.
        if !self.this_byte().is_digit() {
            return Err(ErrorType::TODO);
        }

        // Consumes subsequent digits.
        self.take_while(U8::is_digit);

        Ok(TokenType::IntegerLiteral)
    }

    /// Consumes a line comment.
    fn take_line_comment(&mut self) -> Result<TokenType, ErrorType<'a>> {
        // Consumes subsequent bytes until and including '\n'.
        self.take_until(U8::is_line_feed);

        Ok(TokenType::SinglelineComment)
    }

    /// Consumes a lowercase identifier or keyword.
    fn take_lowercase_identifier(&mut self) -> Result<TokenType, ErrorType<'a>> {
        // Stores current cursor position in stream.
        let start_pos = self.cursor;

        // Consumes subsequent identifier bytes.
        self.take_while(U8::is_identifier_tail);

        // Stores reference to obtained identifier.
        let identifier = &self.text[start_pos..self.cursor];

        // Captures keywords if present or defaults to identifier.
        Ok(match identifier {
            b"if" => TokenType::IfKeyword,
            b"then" => TokenType::ThenKeyword,
            b"else" => TokenType::ElseKeyword,
            b"case" => TokenType::CaseKeyword,
            b"of" => TokenType::OfKeyword,
            b"let" => TokenType::LetKeyword,
            b"in" => TokenType::InKeyword,
            b"infix" => TokenType::InfixKeyword,
            b"left" => TokenType::LeftKeyword,
            b"right" => TokenType::RightKeyword,
            b"non" => TokenType::NonKeyword,
            b"module" => TokenType::ModuleKeyword,
            b"import" => TokenType::ImportKeyword,
            b"exposing" => TokenType::ExposingKeyword,
            b"as" => TokenType::AsKeyword,
            b"where" => TokenType::WhereKeyword,
            b"type" => TokenType::TypeKeyword,
            b"alias" => TokenType::AliasKeyword,
            _ => TokenType::LowercaseIdentifier,
        })
    }

    /// Consumes the minus operator, the arrow operator, a custom operator
    /// beginning with the minus symbol or a single-line comment.
    fn take_minus_operator(&mut self) -> Result<TokenType, ErrorType<'a>> {
        // Consumes '-'.
        self.take_byte();

        // Ejects if stream is exhausted or byte is non-operative symbol.
        if self.end_of_stream() || !self.this_byte().is_operative() {
            return Ok(TokenType::CustomOperator);
        }

        // Ejects if byte is '>'.
        if self.this_byte().is_greater_than() {
            // Consumes '>'.
            self.take_byte();

            return Ok(TokenType::FunctionArrow);
        }

        // Consumes line comment if byte is '-'.
        if self.this_byte().is_minus() {
            return self.take_line_comment();
        }

        // Consumes subsequent operative symbols.
        self.take_while(U8::is_operative);

        Ok(TokenType::CustomOperator)
    }

    /// Consumes a multiline string literal.
    fn take_multiline_string_literal(&mut self) -> Result<TokenType, ErrorType<'a>> {
        loop {
            // Consumes '"'.
            self.take_byte();

            // Errors if stream is exhausted.
            if self.end_of_stream() {
                return Err(ErrorType::TODO);
            }

            // Handles case where byte is '"'.
            if self.this_byte().is_double_quote() {
                // Consumes '"'.
                self.take_byte();

                // Errors if stream is exhausted.
                if self.end_of_stream() {
                    return Err(ErrorType::TODO);
                }

                // Handles case where byte is '"'.
                if self.this_byte().is_double_quote() {
                    // Consumes '"'.
                    self.take_byte();

                    // Errors if stream is exhausted.
                    if self.end_of_stream() {
                        return Err(ErrorType::TODO);
                    }

                    // Handles case where byte is '"'.
                    if self.this_byte().is_double_quote() {
                        break;
                    }
                }
            }
        }

        Ok(TokenType::MultilineStringLiteral)
    }

    /// Consumes a number literal.
    fn take_number_literal(&mut self) -> Result<TokenType, ErrorType<'a>> {
        // Handles case where byte is '0'.
        if self.this_byte().is_0() {
            // Consumes '0'.
            self.take_byte();

            // Eject if stream is exhausted.
            if self.end_of_stream() {
                return Ok(TokenType::IntegerLiteral);
            }

            // Consumes hexadecimal literal if byte is 'X' or 'x'.
            if self.this_byte().is_x() {
                return self.take_hexadecimal_literal();
            }

            // Consumes binary literal if byte is 'B' or 'b'.
            if self.this_byte().is_b() {
                return self.take_binary_literal();
            }

            // Consumes octal literal if byte is 'O' or 'o'.
            if self.this_byte().is_o() {
                return self.take_octal_literal();
            }

            // Releases '0'.
            self.free_byte();
        }

        // Consumes subsequent digits.
        self.take_while(U8::is_digit);

        // Ejects if stream is exhausted.
        if self.end_of_stream() {
            return Ok(TokenType::IntegerLiteral);
        }

        // Consumes floating-point literal if byte is '.'.
        if self.this_byte().is_period() {
            return self.take_float_literal();
        }

        // Consumes integer exponent if byte is 'E' or 'e'.
        if self.this_byte().is_e() {
            return self.take_integer_exponent();
        }

        // Errors if byte is alphabetic.
        if self.this_byte().is_alphabetic() {
            return Err(ErrorType::TODO);
        }

        Ok(TokenType::IntegerLiteral)
    }

    /// Consumes an octal literal.
    fn take_octal_literal(&mut self) -> Result<TokenType, ErrorType<'a>> {
        // Consumes 'O' or 'o'.
        self.take_byte();

        // Errors if stream is exhausted or byte is non-octal.
        if self.end_of_stream() || !self.this_byte().is_octal() {
            return Err(ErrorType::TODO);
        }

        loop {
            // Consumes octal digit.
            self.take_byte();

            // Breaks if stream is exhausted.
            if self.end_of_stream() {
                break;
            }

            // Errors if byte is invalid octal.
            if self.this_byte().is_identifier_tail() && !self.this_byte().is_octal() {
                return Err(ErrorType::TODO);
            }

            // Breaks if byte is non-octal.
            if !self.this_byte().is_octal() {
                break;
            }
        }

        Ok(TokenType::OctalLiteral)
    }

    /// Consumes a custom operator.
    fn take_operator(&mut self) -> Result<TokenType, ErrorType<'a>> {
        // Consumes subsequent operative symbols.
        self.take_while(U8::is_operative);

        Ok(TokenType::CustomOperator)
    }

    /// Consumes a single-line string literal.
    fn take_single_line_string_literal(&mut self) -> Result<TokenType, ErrorType<'a>> {
        loop {
            // Consumes byte.
            self.take_byte();

            // Errors if stream is exhausted.
            if self.end_of_stream() {
                return Err(ErrorType::TODO);
            }

            // Handles case where byte is '\\'.
            if self.this_byte().is_backslash() {
                // Consumes '\\'.
                self.take_byte();

                // Errors if stream is exhausted.
                if self.end_of_stream() {
                    return Err(ErrorType::TODO);
                }
            // Breaks if byte is '"'.
            } else if self.this_byte().is_double_quote() {
                break;
            }
        }

        Ok(TokenType::SinglelineStringLiteral)
    }

    /// Consumes a string literal.
    fn take_string_literal(&mut self) -> Result<TokenType, ErrorType<'a>> {
        // Consumes '"'.
        self.take_byte();

        // Errors if stream is exhausted.
        if self.end_of_stream() {
            return Err(ErrorType::TODO);
        }

        // Handles case where byte is '"'.
        if self.this_byte().is_double_quote() {
            // Consumes '"'.
            self.take_byte();

            // Ejects if stream is exhausted.
            if self.end_of_stream() {
                return Ok(TokenType::SinglelineStringLiteral);
            }

            // Consumes multiline string literal if byte is '"'.
            if self.this_byte().is_double_quote() {
                return self.take_multiline_string_literal();
            }

            return Ok(TokenType::SinglelineStringLiteral);
        }

        self.take_single_line_string_literal()
    }

    /// Consumes a unicode character.
    fn take_unicode_character(&mut self) -> Result<TokenType, ErrorType<'a>> {
        // Stores length of unicode character from leader byte.
        let length = self.this_byte().unicode_length();

        // Consumes leader byte.
        self.take_byte();

        // Consumes trailing bytes.
        for _ in 1..length {
            // Errors if stream is exhausted or invalid byte is found.
            if self.end_of_stream() || !self.this_byte().is_trailing_byte() {
                return Err(ErrorType::TODO);
            }

            // Consumes trailing byte.
            self.take_byte();
        }

        // Errors if stream is exhausted or byte is not '\''.
        if self.end_of_stream() || !self.this_byte().is_single_quote() {
            return Err(ErrorType::TODO);
        }

        Ok(TokenType::CharacterLiteral)
    }

    /// Consumes a unicode escape sequence.
    fn take_unicode_escape_sequence(&mut self) -> Result<TokenType, ErrorType<'a>> {
        // Consumes 'U' or 'u'.
        self.take_byte();

        // Errors if stream is exhausted or byte is not '{'.
        if self.end_of_stream() || !self.this_byte().is_left_brace() {
            return Err(ErrorType::BadUnicodeEscape);
        }

        // Consumes '{'.
        self.take_byte();

        // Errors if stream is exhausted or byte is non-hexadecimal.
        if self.end_of_stream() || !self.this_byte().is_hexadecimal() {
            return Err(ErrorType::BadUnicodeEscape);
        }

        // Stores starting position of code point.
        let start_pos = self.cursor;

        loop {
            // Consumes hexadecimal digit.
            self.take_byte();

            // Errors if stream is exhausted.
            if self.end_of_stream() {
                return Err(ErrorType::BadUnicodeEscape);
            }

            // Breaks if byte is '}'.
            if self.this_byte().is_right_brace() {
                break;
            }

            // Errors if byte is non-hexadecimal.
            if !self.this_byte().is_hexadecimal() {
                return Err(ErrorType::BadUnicodeEscape);
            }
        }

        // Stores code point.
        let code_point = &self.text[start_pos..self.cursor];

        // Errors if code point is invalid.
        if code_point.to_hex() > 0x10FFFF {
            return Err(ErrorType::BadCodePoint);
        }

        // Consumes '}'.
        self.take_byte();

        // Errors if stream is exhausted or byte is not '\''.
        if self.end_of_stream() || !self.this_byte().is_single_quote() {
            return Err(ErrorType::MissingSingleQuote);
        }

        // Consumes '\''.
        self.take_byte();

        Ok(TokenType::CharacterLiteral)
    }

    /// Consumes an uppercase identifier.
    fn take_uppercase_identifier(&mut self) -> Result<TokenType, ErrorType<'a>> {
        // Consumes subsequent identifier bytes.
        self.take_while(U8::is_identifier_tail);

        Ok(TokenType::UppercaseIdentifier)
    }

    /// Consumes the vertical bar or a custom operator beginning with the
    /// vertical bar.
    fn take_vertical_bar(&mut self) -> Result<TokenType, ErrorType<'a>> {
        // Consumes '|'.
        self.take_byte();

        // Ejects if stream is exhausted or byte is non-operative symbol.
        if self.end_of_stream() || !self.this_byte().is_operative() {
            return Ok(TokenType::VerticalBar);
        }

        // Consumes subsequent operative symbols.
        self.take_while(U8::is_operative);

        Ok(TokenType::CustomOperator)
    }

    /// Consumes whitespace.
    fn take_whitespace(&mut self) -> Result<TokenType, ErrorType<'a>> {
        // Increments line number if byte is '\n'.
        if self.this_byte().is_line_feed() {
            self.line_number += 1;
        }

        loop {
            // Consumes whitespace.
            self.take_byte();

            // Breaks if stream is exhausted or byte is non-whitespace.
            if self.end_of_stream() || !self.this_byte().is_whitespace() {
                break;
            }

            // Increments line number if byte is '\n'.
            if self.this_byte().is_line_feed() {
                self.line_number += 1;
            }
        }

        Ok(TokenType::Whitespace)
    }

    /// Determines if the cursor has reached the end of the byte stream.
    #[inline(always)]
    fn end_of_stream(&self) -> bool {
        self.cursor == self.text.len()
    }

    /// Releases byte.
    #[inline(always)]
    fn free_byte(&mut self) {
        self.cursor -= 1;
    }

    /// Consumes byte.
    #[inline(always)]
    fn take_byte(&mut self) {
        self.cursor += 1;
    }

    /// Consumes bytes until the given condition is met.
    fn take_until(&mut self, cond: impl Fn(&u8) -> bool) -> &mut Lexer<'a> {
        loop {
            // Consumes byte.
            self.take_byte();

            // Breaks if stream is exhausted.
            if self.end_of_stream() {
                break;
            }

            // Breaks if condition is met.
            if cond(&self.this_byte()) {
                // Consumes byte.
                self.take_byte();

                break;
            }
        }

        self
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

    /// Returns the current byte in the stream.
    #[inline(always)]
    fn this_byte(&self) -> u8 {
        self.text[self.cursor]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(text: &str, token_type: TokenType) {
        let mut lexer = Lexer::new(text);

        match lexer.next_token_type() {
            Ok(token_type_) => {
                assert_eq!(token_type_, token_type);
            }
            Err(_) => {}
        }
    }

    #[test]
    fn lex_reserved_symbols() {
        check("\\", TokenType::Backslash);
        check(":", TokenType::Colon);
        check(",", TokenType::Comma);
        check("=", TokenType::EqualsSign);
        check("{", TokenType::LeftBrace);
        check("[", TokenType::LeftBracket);
        check("(", TokenType::LeftParenthesis);
        check(".", TokenType::Period);
        check("}", TokenType::RightBrace);
        check("]", TokenType::RightBracket);
        check(")", TokenType::RightParenthesis);
        check("_", TokenType::Underscore);
        check("|", TokenType::VerticalBar);
    }

    #[test]
    fn lex_reserved_operators() {
        check("->", TokenType::FunctionArrow);
        check("..", TokenType::Ellipsis);
    }

    #[test]
    fn lex_single_character_operators() {
        check("!", TokenType::CustomOperator);
        check("%", TokenType::CustomOperator);
        check("&", TokenType::CustomOperator);
        check("*", TokenType::CustomOperator);
        check("+", TokenType::CustomOperator);
        check("-", TokenType::CustomOperator);
        check("/", TokenType::CustomOperator);
        check("<", TokenType::CustomOperator);
        check(">", TokenType::CustomOperator);
        check("?", TokenType::CustomOperator);
        check("^", TokenType::CustomOperator);
    }

    #[test]
    fn lex_double_character_operators() {
        check("|>", TokenType::CustomOperator);
        check("<|", TokenType::CustomOperator);
        check(":>", TokenType::CustomOperator);
        check("<:", TokenType::CustomOperator);
    }

    #[test]
    fn lex_character_literal() {
        check(r#"'a'"#, TokenType::CharacterLiteral);
        check(r#"'0'"#, TokenType::CharacterLiteral);
        check(r#"'Z'"#, TokenType::CharacterLiteral);
        check(r#"'"'"#, TokenType::CharacterLiteral);
        check(r#"'Σ'"#, TokenType::CharacterLiteral);
        check(r#"'🙈'"#, TokenType::CharacterLiteral);
        check(r#"'\t'"#, TokenType::CharacterLiteral);
        check(r#"'\"'"#, TokenType::CharacterLiteral);
        check(r#"'\''"#, TokenType::CharacterLiteral);
        check(r#"'\u{1F648}'"#, TokenType::CharacterLiteral);
    }

    #[test]
    fn lex_integer_literal() {
        check("0", TokenType::IntegerLiteral);
        check("42", TokenType::IntegerLiteral);
        check("9000", TokenType::IntegerLiteral);
        check("12_000", TokenType::IntegerLiteral);
        check("5e3", TokenType::IntegerLiteral);
        check("235e+12", TokenType::IntegerLiteral);
    }

    #[test]
    fn lex_binary_literal() {
        check("0b10101010", TokenType::BinaryLiteral);
        check("0b_0101_0101", TokenType::BinaryLiteral);
        check("0B11110000", TokenType::BinaryLiteral);
        check("0B_0000_1111", TokenType::BinaryLiteral);
    }

    #[test]
    fn lex_octal_literal() {
        check("0o537", TokenType::OctalLiteral);
        check("0o_265_103", TokenType::OctalLiteral);
        check("0O123", TokenType::OctalLiteral);
        check("0O_654_321", TokenType::OctalLiteral);
    }

    #[test]
    fn lex_hexadecimal_literal() {
        check("0xFF", TokenType::HexadecimalLiteral);
        check("0x_00_0A", TokenType::HexadecimalLiteral);
        check("0XFF12", TokenType::HexadecimalLiteral);
        check("0X_A5_2E", TokenType::HexadecimalLiteral);
    }

    #[test]
    fn lex_floating_point_literal() {
        check("3.14", TokenType::FloatingPointLiteral);
        check("0.123_456", TokenType::FloatingPointLiteral);
        check("6.022e23", TokenType::FloatingPointLiteral);
        check("6.022e+23", TokenType::FloatingPointLiteral);
        check("1.602e-19", TokenType::FloatingPointLiteral);
        check("1.602_176_634e-19", TokenType::FloatingPointLiteral);
    }

    #[test]
    fn lex_singleline_string_literal() {
        check(r#""Hello!""#, TokenType::SinglelineStringLiteral);
        check(r#""How are you?""#, TokenType::SinglelineStringLiteral);
        check(r#""🙈🙉🙊""#, TokenType::SinglelineStringLiteral);
        check(r#""this\n\t\"that\"""#, TokenType::SinglelineStringLiteral);
        check(
            r#""\u{1F648}\u{1F649}\u{1F64A}""#,
            TokenType::SinglelineStringLiteral,
        );
    }

    #[test]
    fn lex_multiline_string_literal() {
        check(
            r#""""Triple double quotes let you
               create "multiline strings" which
               can have unescaped quotes and newlines.
               """"#,
            TokenType::MultilineStringLiteral,
        );
    }

    #[test]
    fn lex_lowercase_identifier() {
        check("a", TokenType::LowercaseIdentifier);
        check("hello", TokenType::LowercaseIdentifier);
        check("my_name", TokenType::LowercaseIdentifier);
        check("identifier", TokenType::LowercaseIdentifier);
        check("hi123", TokenType::LowercaseIdentifier);
    }

    #[test]
    fn lex_uppercase_identifier() {
        check("Hello", TokenType::UppercaseIdentifier);
        check("MyName", TokenType::UppercaseIdentifier);
    }

    #[test]
    fn lex_reserved_keywords() {
        check("if", TokenType::IfKeyword);
        check("then", TokenType::ThenKeyword);
        check("else", TokenType::ElseKeyword);
        check("case", TokenType::CaseKeyword);
        check("of", TokenType::OfKeyword);
        check("let", TokenType::LetKeyword);
        check("in", TokenType::InKeyword);
        check("infix", TokenType::InfixKeyword);
        check("left", TokenType::LeftKeyword);
        check("right", TokenType::RightKeyword);
        check("non", TokenType::NonKeyword);
        check("module", TokenType::ModuleKeyword);
        check("import", TokenType::ImportKeyword);
        check("exposing", TokenType::ExposingKeyword);
        check("as", TokenType::AsKeyword);
        check("where", TokenType::WhereKeyword);
        check("type", TokenType::TypeKeyword);
        check("alias", TokenType::AliasKeyword);
    }

    #[test]
    fn lex_whitespace() {
        check("   ", TokenType::Whitespace);
        check("  \n ", TokenType::Whitespace);
    }

    #[test]
    fn lex_singleline_comment() {
        check("-- This is a line comment", TokenType::SinglelineComment);
    }

    #[test]
    fn lex_multiline_comment() {
        check(
            r#"{- This is a block comment
                  {- which can be nested -}
                  {- multiple times. -}
               -}"#,
            TokenType::MultilineComment,
        );
    }
}
