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
            97..=122 | 95 => self.take_lowercase_identifier(),
            48..=57 => self.take_number_literal(),
            34 => self.take_string_literal(),
            39 => self.take_character_literal(),
            61 => self.take_equals_operator(),
            45 => self.take_minus_operator(),
            58 => self.take_colon_operator(),
            46 => self.take_dot_operator(),
            123 => self.take_block_comment(),
            40 => Ok(TokenType::LeftParen),
            41 => Ok(TokenType::RightParen),
            91 => Ok(TokenType::LeftBracket),
            93 => Ok(TokenType::RightBracket),
            44 => Ok(TokenType::Comma),
            125 => Ok(TokenType::RightBrace),
            59 => Ok(TokenType::Semicolon),
            96 => Ok(TokenType::Backtick),
            33..=126 => self.take_operator(),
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

    /// Consumes a binary literal.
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

            // Errors if byte is invalid binary.
            if self.this_byte().is_identifier() && !self.this_byte().is_binary() {
                return Err(ErrorType::TODO);
            }

            // Breaks if byte is non-binary.
            if !self.this_byte().is_binary() {
                break;
            }
        }

        Ok(TokenType::BinLit)
    }

    /// Consumes a block comment.
    fn take_block_comment(&mut self) -> Result<TokenType, ErrorType<'a>> {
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

        Ok(TokenType::BlockComment)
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

            return Ok(TokenType::CharLit);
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

        Ok(TokenType::CharLit)
    }

    /// Consumes the colon operator or a custom operator beginning with the
    /// colon symbol.
    fn take_colon_operator(&mut self) -> Result<TokenType, ErrorType<'a>> {
        // Consumes ':'.
        self.take_byte();

        // Ejects if stream is exhausted or byte is non-customizable symbol.
        if self.end_of_stream() || !self.this_byte().is_customizable_symbol() {
            return Ok(TokenType::Colon);
        }

        // Consumes subsequent customizable symbols.
        self.take_while(U8::is_customizable_symbol);

        Ok(TokenType::Operator)
    }

    /// Consumes the dot operator or the double dot operator.
    fn take_dot_operator(&mut self) -> Result<TokenType, ErrorType<'a>> {
        // Consumes '.'.
        self.take_byte();

        // Ejects if stream is exhausted.
        if self.end_of_stream() {
            return Ok(TokenType::Dot);
        }

        // Ejects if byte is '.'.
        if self.this_byte().is_period() {
            // Consumes '.'.
            self.take_byte();

            return Ok(TokenType::DoubleDot);
        }

        Ok(TokenType::Dot)
    }

    /// Consumes the equals operator or a custom operator beginning with the
    /// equals symbol.
    fn take_equals_operator(&mut self) -> Result<TokenType, ErrorType<'a>> {
        // Consumes '='.
        self.take_byte();

        // Ejects if stream is exhausted or byte is non-customizable symbol.
        if self.end_of_stream() || !self.this_byte().is_customizable_symbol() {
            return Ok(TokenType::Equals);
        }

        // Consumes subsequent customizable symbols.
        self.take_while(U8::is_customizable_symbol);

        Ok(TokenType::Operator)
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

        Ok(TokenType::FloatLit)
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
            return Ok(TokenType::FloatLit);
        }

        // Consumes floating-point literal exponent if byte is 'E' or 'e'.
        if self.this_byte().is_e() {
            return self.take_float_exponent();
        }

        // Errors if byte is alphabetic.
        if self.this_byte().is_alphabetic() {
            return Err(ErrorType::TODO);
        }

        Ok(TokenType::FloatLit)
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
            if self.this_byte().is_identifier() && !self.this_byte().is_hexadecimal() {
                return Err(ErrorType::TODO);
            }

            // Breaks if byte is non-hexadecimal.
            if !self.this_byte().is_hexadecimal() {
                break;
            }
        }

        Ok(TokenType::HexLit)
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

        Ok(TokenType::IntLit)
    }

    /// Consumes a line comment.
    fn take_line_comment(&mut self) -> Result<TokenType, ErrorType<'a>> {
        // Consumes subsequent bytes until and including '\n'.
        self.take_until(U8::is_line_feed);

        Ok(TokenType::LineComment)
    }

    /// Consumes a lowercase identifier or keyword.
    fn take_lowercase_identifier(&mut self) -> Result<TokenType, ErrorType<'a>> {
        // Stores current cursor position in stream.
        let start_pos = self.cursor;

        // Consumes subsequent identifier bytes.
        self.take_while(U8::is_identifier);

        // Stores reference to obtained identifier.
        let identifier = &self.text[start_pos..self.cursor];

        // Captures keywords if present or defaults to identifier.
        Ok(match identifier {
            b"if" => TokenType::If,
            b"then" => TokenType::Then,
            b"else" => TokenType::Else,
            b"case" => TokenType::Case,
            b"of" => TokenType::Of,
            b"let" => TokenType::Let,
            b"in" => TokenType::In,
            b"infix" => TokenType::Infix,
            b"left" => TokenType::Left,
            b"right" => TokenType::Right,
            b"non" => TokenType::Non,
            b"module" => TokenType::Module,
            b"import" => TokenType::Import,
            b"exposing" => TokenType::Exposing,
            b"as" => TokenType::As,
            b"where" => TokenType::Where,
            b"type" => TokenType::Type,
            b"alias" => TokenType::Alias,
            _ => TokenType::LowerIdent,
        })
    }

    /// Consumes the minus operator, the arrow operator, a custom operator
    /// beginning with the minus symbol or a single-line comment.
    fn take_minus_operator(&mut self) -> Result<TokenType, ErrorType<'a>> {
        // Consumes '-'.
        self.take_byte();

        // Ejects if stream is exhausted or byte is non-customizable symbol.
        if self.end_of_stream() || !self.this_byte().is_customizable_symbol() {
            return Ok(TokenType::Operator);
        }

        // Ejects if byte is '>'.
        if self.this_byte().is_greater_than() {
            // Consumes '>'.
            self.take_byte();

            return Ok(TokenType::Arrow);
        }

        // Consumes line comment if byte is '-'.
        if self.this_byte().is_minus() {
            return self.take_line_comment();
        }

        // Consumes subsequent customizable symbols.
        self.take_while(U8::is_customizable_symbol);

        Ok(TokenType::Operator)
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

        Ok(TokenType::TextLit)
    }

    /// Consumes a number literal.
    fn take_number_literal(&mut self) -> Result<TokenType, ErrorType<'a>> {
        // Handles case where byte is '0'.
        if self.this_byte().is_0() {
            // Consumes '0'.
            self.take_byte();

            // Eject if stream is exhausted.
            if self.end_of_stream() {
                return Ok(TokenType::IntLit);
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
            return Ok(TokenType::IntLit);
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

        Ok(TokenType::IntLit)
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
            if self.this_byte().is_identifier() && !self.this_byte().is_octal() {
                return Err(ErrorType::TODO);
            }

            // Breaks if byte is non-octal.
            if !self.this_byte().is_octal() {
                break;
            }
        }

        Ok(TokenType::OctLit)
    }

    /// Consumes a custom operator.
    fn take_operator(&mut self) -> Result<TokenType, ErrorType<'a>> {
        // Consumes subsequent customizable symbols.
        self.take_while(U8::is_customizable_symbol);

        Ok(TokenType::Operator)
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

        Ok(TokenType::StrLit)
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
                return Ok(TokenType::StrLit);
            }

            // Consumes multiline string literal if byte is '"'.
            if self.this_byte().is_double_quote() {
                return self.take_multiline_string_literal();
            }

            return Ok(TokenType::StrLit);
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

        Ok(TokenType::CharLit)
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

        Ok(TokenType::CharLit)
    }

    /// Consumes an uppercase identifier.
    fn take_uppercase_identifier(&mut self) -> Result<TokenType, ErrorType<'a>> {
        // Consumes subsequent identifier bytes.
        self.take_while(U8::is_identifier);

        Ok(TokenType::UpperIdent)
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
    fn lex_lowercase_identifier() {
        check("a", TokenType::LowerIdent);
        check("hello", TokenType::LowerIdent);
        check("my_name", TokenType::LowerIdent);
        check("identifier", TokenType::LowerIdent);
        check("hi123", TokenType::LowerIdent);
    }

    #[test]
    fn lex_uppercase_identifier() {
        check("Hello", TokenType::UpperIdent);
        check("MyName", TokenType::UpperIdent);
    }

    #[test]
    fn lex_keywords() {
        check("if", TokenType::If);
        check("then", TokenType::Then);
        check("else", TokenType::Else);
        check("case", TokenType::Case);
        check("of", TokenType::Of);
        check("let", TokenType::Let);
        check("in", TokenType::In);
        check("infix", TokenType::Infix);
        check("left", TokenType::Left);
        check("right", TokenType::Right);
        check("non", TokenType::Non);
        check("module", TokenType::Module);
        check("import", TokenType::Import);
        check("exposing", TokenType::Exposing);
        check("as", TokenType::As);
        check("where", TokenType::Where);
        check("type", TokenType::Type);
        check("alias", TokenType::Alias);
    }

    #[test]
    fn lex_whitespace() {
        check("   ", TokenType::Whitespace);
        check("  \n ", TokenType::Whitespace);
    }

    #[test]
    fn lex_line_comment() {
        check("-- This is a line comment", TokenType::LineComment);
    }

    #[test]
    fn lex_block_comment() {
        check(
            r#"{- This is a block comment
                  {- which can be nested -}
                  {- multiple times. -}
               -}"#,
            TokenType::BlockComment,
        );
    }
}
