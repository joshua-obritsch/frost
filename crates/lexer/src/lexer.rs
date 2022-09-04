use crate::error::*;
use crate::token::*;
use crate::u8::*;

/// A lexer that can scan a stream of bytes.
pub struct Lexer<'a> {
    /// The byte stream.
    pub text: &'a [u8],

    /// A list of tokens.
    pub tokens: Vec<Token<'a>>,

    /// The offset to the cursor relative to the start of the byte stream.
    cursor: usize,

    /// The number of the line in which the next token is found.
    next_line_number: usize,

    /// The offset to the start of the line in which the next token is found relative
    /// to the start of the byte stream.
    next_line_start: usize,

    /// The number of the line in which the current token is found.
    line_number: usize,

    /// The offset to the start of the line in which the current token is found
    /// relative to the start of the byte stream.
    line_start: usize,

    /// The offset to the start of a token relative to the start of the byte stream.
    token_start: usize,
}

impl<'a> Lexer<'a> {
    /** ||> Constructors ************************************************************/

    /// Creates a new lexer.
    pub fn new(text: &'a str) -> Lexer {
        Lexer {
            text: text.as_bytes(),
            tokens: Vec::new(),
            cursor: 0,
            next_line_number: 0,
            next_line_start: 0,
            line_number: 0,
            line_start: 0,
            token_start: 0,
        }
    }

    /** ||> Scanning ****************************************************************/

    /// Scans the entire byte stream.
    pub fn scan(&mut self) -> Result<(), LexicalError<'a>> {
        loop {
            // Breaks if stream is exhausted.
            if self.end_of_stream() {
                break;
            }

            // Stores current cursor position in stream marking start of token.
            self.token_start = self.cursor;

            // Handles next token type in stream.
            match self.next_token_type() {
                Ok(token_type) => {
                    // Stores current cursor position in stream marking end of token.
                    let token_end = self.cursor;

                    // Stores reference to token text.
                    let lexeme = &self.text[self.token_start..token_end];

                    // Determines if indentation should be skipped.
                    let skip_indentation = match self.tokens.last() {
                        Some(last_token) => {
                            // Do not skip if last token was newline.
                            if last_token.type_ == TokenType::Newline {
                                false
                            // Skip if last token was not newline.
                            } else {
                                true
                            }
                        }
                        // Do not skip if first token is indentation.
                        None => false,
                    };

                    if token_type != TokenType::Indentation || !skip_indentation {
                        // Adds token to vector.
                        self.tokens.push(Token {
                            line_number: self.line_number,
                            line_offset: self.token_start - self.line_start,
                            line_start: self.line_start,
                            type_: token_type,
                            value: lexeme,
                        });
                    }

                    // Increments line number and sets line start for next token.
                    self.line_number = self.next_line_number;
                    self.line_start = self.next_line_start;
                }
                Err(error_type) => {
                    // Ejects if anomalie is encountered.
                    return Err(self.take_error(error_type));
                }
            }
        }

        Ok(())
    }

    /// Retrieves the next token type in the stream.
    fn next_token_type(&mut self) -> Result<TokenType, ErrorType> {
        match self.this_byte() {
            // Matches whitespace.
            10 => self.take_newline(),
            9..=13 | 32 => self.take_indentation(),

            // Matches complex expressions.
            b'a'..=b'z' => self.take_lowercase_identifier(),
            b'A'..=b'Z' => self.take_uppercase_identifier(),
            b'0'..=b'9' => self.take_number_literal(),
            b'\'' => self.take_character_literal(),
            b'"' => self.take_string_literal(),
            b'-' => self.take_minus_sign(),
            b'{' => self.take_left_brace(),
            b'=' => self.take_equals_sign(),
            b':' => self.take_colon(),
            b'.' => self.take_period(),
            b'|' => self.take_vertical_bar(),

            // Matches valid characters.
            b'(' => Ok(TokenType::LeftParenthesis),
            b')' => Ok(TokenType::RightParenthesis),
            b',' => Ok(TokenType::Comma),
            b'[' => Ok(TokenType::LeftBracket),
            b'\\' => Ok(TokenType::Backslash),
            b']' => Ok(TokenType::RightBracket),
            b'_' => Ok(TokenType::Underscore),
            b'}' => Ok(TokenType::RightBrace),

            // Matches invalid characters.
            b'#' => Err(ErrorType::InvalidNumberSign),
            b'$' => Err(ErrorType::InvalidDollarSign),
            b';' => Err(ErrorType::InvalidSemicolon),
            b'@' => Err(ErrorType::InvalidAtSign),
            b'`' => Err(ErrorType::InvalidBacktick),
            b'~' => Err(ErrorType::InvalidTilde),

            // Matches operative symbols.
            b'!'..=b'^' => self.take_operator(),

            // Matches invalid characters.
            _ => Err(ErrorType::InvalidCharacter),
        }
    }

    /** ||> Error Handling **********************************************************/

    /// Captures an error.
    fn take_error(&mut self, error_type: ErrorType) -> LexicalError<'a> {
        // Initializes line end to current cursor position.
        let mut line_end = self.cursor;

        // Consumes bytes until '\n' is found.
        loop {
            // Breaks if stream is exhausted.
            if line_end == self.text.len() {
                break;
            }

            // Breaks if byte is '\n'.
            if self.text[line_end].is_line_feed() {
                break;
            }

            // Increments line end.
            line_end += 1;
        }

        LexicalError {
            error_type,
            line_number: self.line_number + 1,
            line_text: &self.text[self.line_start..line_end],
            token_start: self.token_start - self.line_start,
            token_end: self.cursor - self.line_start,
        }
    }

    /** ||> Token Consumption *******************************************************/

    /**  |> Whitespace **************************************************************/

    /// Consumes indentation.
    fn take_indentation(&mut self) -> Result<TokenType, ErrorType> {
        loop {
            // Consumes whitespace.
            self.take_byte();

            // Breaks if stream is exhausted or byte is non-whitespace.
            if self.end_of_stream() || !self.this_byte().is_whitespace() {
                break;
            }
        }

        Ok(TokenType::Indentation)
    }

    /// Consumes a newline.
    fn take_newline(&mut self) -> Result<TokenType, ErrorType> {
        // Consumes newline.
        self.take_byte();

        // Increments line number.
        self.next_line_number += 1;

        // Sets line start to cursor position.
        self.next_line_start = self.cursor;

        Ok(TokenType::Newline)
    }

    /**  |> Identifiers *************************************************************/

    /// Consumes a lowercase identifier or keyword.
    fn take_lowercase_identifier(&mut self) -> Result<TokenType, ErrorType> {
        // Stores token start position in stream.
        let start_pos = self.cursor;

        // Consumes subsequent trailing identifier bytes.
        self.take_while(U8::is_identifier_tail);

        // Stores reference to token text.
        let text = &self.text[start_pos..self.cursor];

        // Captures keywords if present or defaults to lowercase identifier.
        Ok(match text {
            b"type" => TokenType::TypeKeyword,
            b"alias" => TokenType::AliasKeyword,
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
            _ => TokenType::LowercaseIdentifier,
        })
    }

    /// Consumes an uppercase identifier.
    fn take_uppercase_identifier(&mut self) -> Result<TokenType, ErrorType> {
        // Consumes subsequent trailing identifier bytes.
        self.take_while(U8::is_identifier_tail);

        Ok(TokenType::UppercaseIdentifier)
    }

    /**  |> Numbers *****************************************************************/

    /// Consumes a number literal.
    fn take_number_literal(&mut self) -> Result<TokenType, ErrorType> {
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
        self.take_while(U8::is_digit_tail);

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

        // Errors if byte is otherwise alphabetic.
        if self.this_byte().is_alphabetic() {
            return Err(ErrorType::InvalidInteger);
        }

        Ok(TokenType::IntegerLiteral)
    }

    /// Consumes a binary literal.
    fn take_binary_literal(&mut self) -> Result<TokenType, ErrorType> {
        // Consumes 'B' or 'b'.
        self.take_byte();

        // Errors if stream is exhausted or byte is non-binary.
        if self.end_of_stream() || !self.this_byte().is_binary_head() {
            self.free_byte();

            return Err(ErrorType::InvalidBinary);
        }

        loop {
            // Consumes binary digit.
            self.take_byte();

            // Breaks if stream is exhausted.
            if self.end_of_stream() {
                break;
            }

            // Continues if byte is binary digit.
            if self.this_byte().is_binary_tail() {
                continue;
            }

            // Errors if byte is otherwise alphanumeric.
            if self.this_byte().is_alphanumeric() {
                return Err(ErrorType::InvalidBinary);
            }

            break;
        }

        Ok(TokenType::BinaryLiteral)
    }

    /// Consumes an octal literal.
    fn take_octal_literal(&mut self) -> Result<TokenType, ErrorType> {
        // Consumes 'O' or 'o'.
        self.take_byte();

        // Errors if stream is exhausted or byte is non-octal.
        if self.end_of_stream() || !self.this_byte().is_octal_head() {
            self.free_byte();

            return Err(ErrorType::InvalidOctal);
        }

        loop {
            // Consumes octal digit.
            self.take_byte();

            // Breaks if stream is exhausted.
            if self.end_of_stream() {
                break;
            }

            // Continues if byte is octal.
            if self.this_byte().is_octal_tail() {
                continue;
            }

            // Errors if byte is otherwise alphanumeric.
            if self.this_byte().is_alphanumeric() {
                return Err(ErrorType::InvalidOctal);
            }

            break;
        }

        Ok(TokenType::OctalLiteral)
    }

    /// Consumes a hexadecimal literal.
    fn take_hexadecimal_literal(&mut self) -> Result<TokenType, ErrorType> {
        // Consumes 'X' or 'x'.
        self.take_byte();

        // Errors if stream is exhausted or byte is non-hexadecimal.
        if self.end_of_stream() || !self.this_byte().is_hexadecimal_head() {
            self.free_byte();

            return Err(ErrorType::InvalidHexadecimal);
        }

        loop {
            // Consumes hexadecimal digit.
            self.take_byte();

            // Breaks if stream is exhausted.
            if self.end_of_stream() {
                break;
            }

            // Continues if byte is hexadecimal.
            if self.this_byte().is_hexadecimal_tail() {
                continue;
            }

            // Errors if byte is otherwise alphanumeric.
            if self.this_byte().is_alphanumeric() {
                return Err(ErrorType::InvalidHexadecimal);
            }

            break;
        }

        Ok(TokenType::HexadecimalLiteral)
    }

    /// Consumes an integer literal exponent.
    fn take_integer_exponent(&mut self) -> Result<TokenType, ErrorType> {
        // Consumes 'E' or 'e'.
        self.take_byte();

        // Errors if stream is exhausted.
        if self.end_of_stream() {
            self.free_byte();

            return Err(ErrorType::InvalidInteger);
        }

        // Handles case where byte is '+'.
        if self.this_byte().is_plus() {
            // Consumes '+'.
            self.take_byte();

            // Errors if stream is exhausted
            if self.end_of_stream() {
                self.free_byte();

                return Err(ErrorType::InvalidInteger);
            }
        }

        // Errors if byte is non-digit.
        if !self.this_byte().is_digit_head() {
            return Err(ErrorType::InvalidInteger);
        }

        // Consumes subsequent digits.
        self.take_while(U8::is_digit_head);

        Ok(TokenType::IntegerLiteral)
    }

    /// Consumes a floating-point literal.
    fn take_float_literal(&mut self) -> Result<TokenType, ErrorType> {
        // Consumes '.'.
        self.take_byte();

        // Errors if stream is exhausted or byte is non-digit.
        if self.end_of_stream() || !self.this_byte().is_digit_head() {
            // Releases '.'.
            self.free_byte();

            return Err(ErrorType::InvalidFloat);
        }

        // Consumes subsequent digits.
        self.take_while(U8::is_digit_tail);

        // Ejects if stream is exhausted.
        if self.end_of_stream() {
            return Ok(TokenType::FloatingPointLiteral);
        }

        // Consumes floating-point literal exponent if byte is 'E' or 'e'.
        if self.this_byte().is_e() {
            return self.take_float_exponent();
        }

        // Errors if byte is otherwise alphabetic.
        if self.this_byte().is_alphabetic() {
            return Err(ErrorType::InvalidFloat);
        }

        Ok(TokenType::FloatingPointLiteral)
    }

    /// Consumes a floating-point literal exponent.
    fn take_float_exponent(&mut self) -> Result<TokenType, ErrorType> {
        // Consumes 'E' or 'e'.
        self.take_byte();

        // Errors if stream is exhausted.
        if self.end_of_stream() {
            self.free_byte();

            return Err(ErrorType::InvalidFloat);
        }

        // Handles case where byte is '+' or '-'.
        if self.this_byte().is_additive() {
            // Consumes '+' or '-'.
            self.take_byte();

            // Errors if stream is exhausted
            if self.end_of_stream() {
                self.free_byte();

                return Err(ErrorType::InvalidFloat);
            }
        }

        // Errors if byte is non-digit.
        if !self.this_byte().is_digit_head() {
            return Err(ErrorType::InvalidFloat);
        }

        // Consumes subsequent digits.
        self.take_while(U8::is_digit_head);

        Ok(TokenType::FloatingPointLiteral)
    }

    /**  |> Character Literals ******************************************************/

    /// Consumes a character literal.
    fn take_character_literal(&mut self) -> Result<TokenType, ErrorType> {
        // Consumes '\''.
        self.take_byte();

        // Errors if stream is exhausted.
        if self.end_of_stream() || self.this_byte().is_control() {
            return Err(ErrorType::MissingSingleQuote);
        }

        // Errors if byte is '\''.
        if self.this_byte().is_single_quote() {
            return Err(ErrorType::EmptyCharacter);
        }

        // Handles case where byte is '\\'.
        if self.this_byte().is_backslash() {
            // Consumes '\\'.
            self.take_byte();

            // Errors if stream is exhausted.
            if self.end_of_stream() {
                return Err(ErrorType::InvalidEscapeSequence);
            }

            // Consumes unicode escape sequence if byte is 'U' or 'u'.
            if self.this_byte().is_u() {
                return self.take_unicode_escape_sequence();
            }

            // Errors if byte is non-escape character.
            if !self.this_byte().is_escape() {
                return Err(ErrorType::InvalidEscapeSequence);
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

    /// Consumes a unicode character.
    fn take_unicode_character(&mut self) -> Result<TokenType, ErrorType> {
        // Stores length of unicode character from leader byte.
        let length = self.this_byte().unicode_length();

        // Consumes leader byte.
        self.take_byte();

        // Consumes trailing bytes.
        for _ in 1..length {
            // Errors if stream is exhausted or invalid byte is found.
            if self.end_of_stream() || !self.this_byte().is_trailing_byte() {
                return Err(ErrorType::InvalidCharacter);
            }

            // Consumes trailing byte.
            self.take_byte();
        }

        // Errors if stream is exhausted or byte is not '\''.
        if self.end_of_stream() || !self.this_byte().is_single_quote() {
            for _ in 1..length {
                self.free_byte();
            }

            return Err(ErrorType::MissingSingleQuote);
        }

        Ok(TokenType::CharacterLiteral)
    }

    /// Consumes a unicode escape sequence.
    fn take_unicode_escape_sequence(&mut self) -> Result<TokenType, ErrorType> {
        // Consumes 'U' or 'u'.
        self.take_byte();

        // Errors if stream is exhausted or byte is not '{'.
        if self.end_of_stream() || !self.this_byte().is_left_brace() {
            return Err(ErrorType::InvalidUnicodeEscapeSequence);
        }

        // Consumes '{'.
        self.take_byte();

        // Errors if stream is exhausted or byte is non-hexadecimal.
        if self.end_of_stream() || !self.this_byte().is_hexadecimal_head() {
            return Err(ErrorType::InvalidUnicodeEscapeSequence);
        }

        loop {
            // Consumes hexadecimal digit.
            self.take_byte();

            // Errors if stream is exhausted.
            if self.end_of_stream() {
                return Err(ErrorType::InvalidUnicodeEscapeSequence);
            }

            // Breaks if byte is '}'.
            if self.this_byte().is_right_brace() {
                break;
            }

            // Errors if byte is non-hexadecimal.
            if !self.this_byte().is_hexadecimal_head() {
                return Err(ErrorType::InvalidUnicodeEscapeSequence);
            }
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

    /**  |> String Literals *********************************************************/

    /// Consumes a string literal.
    fn take_string_literal(&mut self) -> Result<TokenType, ErrorType> {
        // Consumes '"'.
        self.take_byte();

        // Errors if stream is exhausted.
        if self.end_of_stream() {
            return Err(ErrorType::NonTerminatingString);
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

    /// Consumes a singleline string literal.
    fn take_single_line_string_literal(&mut self) -> Result<TokenType, ErrorType> {
        loop {
            // Consumes byte.
            self.take_byte();

            // Errors if stream is exhausted.
            if self.end_of_stream() {
                return Err(ErrorType::NonTerminatingString);
            }

            // Continues if byte is '\\'.
            if self.this_byte().is_backslash() {
                continue;
            }

            // Breaks if byte is '"'.
            if self.this_byte().is_double_quote() {
                break;
            }
        }

        Ok(TokenType::SinglelineStringLiteral)
    }

    /// Consumes a multiline string literal.
    fn take_multiline_string_literal(&mut self) -> Result<TokenType, ErrorType> {
        loop {
            // Consumes '"'.
            self.take_byte();

            // Errors if stream is exhausted.
            if self.end_of_stream() {
                self.free_byte();

                return Err(ErrorType::NonTerminatingMultilineString);
            }

            // Handles case where byte is '"'.
            if self.this_byte().is_double_quote() {
                // Consumes '"'.
                self.take_byte();

                // Errors if stream is exhausted.
                if self.end_of_stream() {
                    return Err(ErrorType::NonTerminatingMultilineString);
                }

                // Handles case where byte is '"'.
                if self.this_byte().is_double_quote() {
                    // Consumes '"'.
                    self.take_byte();

                    // Errors if stream is exhausted.
                    if self.end_of_stream() {
                        return Err(ErrorType::NonTerminatingMultilineString);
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

    /**  |> Comments ****************************************************************/

    /// Consumes the minus sign, the arrow operator, a custom operator beginning with
    /// the minus sign or a single-line comment.
    fn take_minus_sign(&mut self) -> Result<TokenType, ErrorType> {
        // Consumes '-'.
        self.take_byte();

        // Ejects if stream is exhausted or byte is non-operative.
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

    /// Consumes the left brace or a multiline comment.
    fn take_left_brace(&mut self) -> Result<TokenType, ErrorType> {
        // Consumes '{'
        self.take_byte();

        // Ejects if stream is exhausted or byte is not '-'.
        if self.end_of_stream() || !self.this_byte().is_minus() {
            return Ok(TokenType::LeftBrace);
        }

        self.take_multiline_comment()
    }

    /// Consumes a line comment.
    fn take_line_comment(&mut self) -> Result<TokenType, ErrorType> {
        // Consumes subsequent bytes until but excluding '\n'.
        self.take_until(U8::is_line_feed);

        Ok(TokenType::SinglelineComment)
    }

    /// Consumes a multiline comment.
    fn take_multiline_comment(&mut self) -> Result<TokenType, ErrorType> {
        // Defines a counter for nested comments.
        let mut counter = 0;

        loop {
            // Consumes byte.
            self.take_byte();

            // Errors if stream is exhausted.
            if self.end_of_stream() {
                return Err(ErrorType::NonTerminatingMultilineComment);
            }

            // Handles case where byte is '{'.
            if self.this_byte().is_left_brace() {
                // Consumes '{'.
                self.take_byte();

                // Errors if stream is exhausted.
                if self.end_of_stream() {
                    return Err(ErrorType::NonTerminatingMultilineComment);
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
                    return Err(ErrorType::NonTerminatingMultilineComment);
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

    /**  |> Operators ***************************************************************/

    /// Consumes the equals sign or a custom operator beginning with the equals sign.
    fn take_equals_sign(&mut self) -> Result<TokenType, ErrorType> {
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

    /// Consumes the colon or a custom operator beginning with the colon.
    fn take_colon(&mut self) -> Result<TokenType, ErrorType> {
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

    /// Consumes the period, the ellipsis or a custom operator beginning with the period
    /// or the ellipsis.
    fn take_period(&mut self) -> Result<TokenType, ErrorType> {
        // Consumes '.'.
        self.take_byte();

        // Ejects if stream is exhausted.
        if self.end_of_stream() {
            return Ok(TokenType::Period);
        }

        // Handles case where byte is '.'.
        if self.this_byte().is_period() {
            // Consumes '.'.
            self.take_byte();

            // Ejects if stream is exhausted or byte is non-operative.
            if self.end_of_stream() || !self.this_byte().is_operative() {
                return Ok(TokenType::Ellipsis);
            }

            // Consumes subsequent operative symbols.
            self.take_while(U8::is_operative);

            return Ok(TokenType::CustomOperator);
        }

        // Ejects if byte is non-operative.
        if !self.this_byte().is_operative() {
            return Ok(TokenType::Period);
        }

        // Consumes subsequent operative symbols.
        self.take_while(U8::is_operative);

        Ok(TokenType::CustomOperator)
    }

    /// Consumes the vertical bar or a custom operator beginning with the
    /// vertical bar.
    fn take_vertical_bar(&mut self) -> Result<TokenType, ErrorType> {
        // Consumes '|'.
        self.take_byte();

        // Ejects if stream is exhausted or byte is non-operative.
        if self.end_of_stream() || !self.this_byte().is_operative() {
            return Ok(TokenType::VerticalBar);
        }

        // Consumes subsequent operative symbols.
        self.take_while(U8::is_operative);

        Ok(TokenType::CustomOperator)
    }

    /// Consumes a custom operator.
    fn take_operator(&mut self) -> Result<TokenType, ErrorType> {
        // Consumes subsequent operative symbols.
        self.take_while(U8::is_operative);

        Ok(TokenType::CustomOperator)
    }

    /** ||> Helpers *****************************************************************/

    /**  |> Cursor Position *********************************************************/

    /// Retrieves the current byte in the stream.
    #[inline(always)]
    fn this_byte(&self) -> u8 {
        self.text[self.cursor]
    }

    /// Consumes byte.
    #[inline(always)]
    fn take_byte(&mut self) {
        self.cursor += 1;
    }

    /// Releases byte.
    #[inline(always)]
    fn free_byte(&mut self) {
        self.cursor -= 1;
    }

    /// Determines if the cursor has reached the end of the byte stream.
    #[inline(always)]
    fn end_of_stream(&self) -> bool {
        self.cursor == self.text.len()
    }

    /**  |> Byte Consumption ********************************************************/

    /// Consumes bytes until the given condition is met.
    fn take_until(&mut self, cond: impl Fn(&u8) -> bool) -> &mut Lexer<'a> {
        loop {
            // Consumes byte.
            self.take_byte();

            // Breaks if stream is exhausted or condition is met.
            if self.end_of_stream() || cond(&self.this_byte()) {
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
}

#[cfg(test)]
mod tests {
    use super::*;

    /** ||> Tests *******************************************************************/

    /**  |> Whitespace **************************************************************/

    #[test]
    fn lex_whitespace() {
        check_pass("   ", TokenType::Indentation);
        check_pass("\n", TokenType::Newline);
    }

    /**  |> Identifiers *************************************************************/

    #[test]
    fn lex_lowercase_identifier() {
        check_pass("a", TokenType::LowercaseIdentifier);
        check_pass("hello", TokenType::LowercaseIdentifier);
        check_pass("my_name", TokenType::LowercaseIdentifier);
        check_pass("identifier", TokenType::LowercaseIdentifier);
        check_pass("hi123", TokenType::LowercaseIdentifier);
    }

    #[test]
    fn lex_uppercase_identifier() {
        check_pass("Hello", TokenType::UppercaseIdentifier);
        check_pass("MyName", TokenType::UppercaseIdentifier);
    }

    /**  |> Numbers *****************************************************************/

    #[test]
    fn lex_binary_literal() {
        check_pass("0b10101010", TokenType::BinaryLiteral);
        check_pass("0b0101_0101", TokenType::BinaryLiteral);
        check_pass("0B11110000", TokenType::BinaryLiteral);
        check_pass("0B0000_1111", TokenType::BinaryLiteral);

        check_fail("0b", ErrorType::InvalidBinary);
        check_fail("0B0101f", ErrorType::InvalidBinary);
    }

    #[test]
    fn lex_octal_literal() {
        check_pass("0o537", TokenType::OctalLiteral);
        check_pass("0O265_103", TokenType::OctalLiteral);
        check_pass("0o123", TokenType::OctalLiteral);
        check_pass("0O654_321", TokenType::OctalLiteral);

        check_fail("0o", ErrorType::InvalidOctal);
        check_fail("0o123h", ErrorType::InvalidOctal);
    }

    #[test]
    fn lex_hexadecimal_literal() {
        check_pass("0xFF", TokenType::HexadecimalLiteral);
        check_pass("0x00_0A", TokenType::HexadecimalLiteral);
        check_pass("0XFF12", TokenType::HexadecimalLiteral);
        check_pass("0XA5_2E", TokenType::HexadecimalLiteral);

        check_fail("0x", ErrorType::InvalidHexadecimal);
        check_fail("0xc37ej", ErrorType::InvalidHexadecimal);
    }

    #[test]
    fn lex_integer_literal() {
        check_pass("0", TokenType::IntegerLiteral);
        check_pass("42", TokenType::IntegerLiteral);
        check_pass("9000", TokenType::IntegerLiteral);
        check_pass("12_000", TokenType::IntegerLiteral);
        check_pass("5e3", TokenType::IntegerLiteral);
        check_pass("235e+12", TokenType::IntegerLiteral);

        check_fail("5e", ErrorType::InvalidInteger);
        check_fail("5e+", ErrorType::InvalidInteger);
        check_fail("5ef", ErrorType::InvalidInteger);
    }

    #[test]
    fn lex_floating_point_literal() {
        check_pass("3.14", TokenType::FloatingPointLiteral);
        check_pass("0.123_456", TokenType::FloatingPointLiteral);
        check_pass("6.022e23", TokenType::FloatingPointLiteral);
        check_pass("6.022e+23", TokenType::FloatingPointLiteral);
        check_pass("1.602e-19", TokenType::FloatingPointLiteral);
        check_pass("1.602_176_634e-19", TokenType::FloatingPointLiteral);

        check_fail("1.", ErrorType::InvalidFloat);
        check_fail("1.5r", ErrorType::InvalidFloat);
        check_fail("1.5e", ErrorType::InvalidFloat);
        check_fail("1.5e+", ErrorType::InvalidFloat);
        check_fail("1.5e-", ErrorType::InvalidFloat);
        check_fail("1.5ez", ErrorType::InvalidFloat);
        check_fail("1.5e+t", ErrorType::InvalidFloat);
        check_fail("1.5e-e", ErrorType::InvalidFloat);
    }

    /**  |> Character Literals ******************************************************/

    #[test]
    fn lex_character_literal() {
        check_pass(r#"'a'"#, TokenType::CharacterLiteral);
        check_pass(r#"'0'"#, TokenType::CharacterLiteral);
        check_pass(r#"'Z'"#, TokenType::CharacterLiteral);
        check_pass(r#"'"'"#, TokenType::CharacterLiteral);
        check_pass(r#"'Σ'"#, TokenType::CharacterLiteral);
        check_pass(r#"'🙈'"#, TokenType::CharacterLiteral);
        check_pass(r#"'\t'"#, TokenType::CharacterLiteral);
        check_pass(r#"'\"'"#, TokenType::CharacterLiteral);
        check_pass(r#"'\''"#, TokenType::CharacterLiteral);
        check_pass(r#"'\u{1F648}'"#, TokenType::CharacterLiteral);

        check_fail("''", ErrorType::EmptyCharacter);
        check_fail("'", ErrorType::MissingSingleQuote);
        check_fail("'\n", ErrorType::MissingSingleQuote);
        check_fail("'a", ErrorType::MissingSingleQuote);
        check_fail("'ab", ErrorType::MissingSingleQuote);
        check_fail("'\\n", ErrorType::MissingSingleQuote);
        check_fail("'\\nb", ErrorType::MissingSingleQuote);
        check_fail("'\\u{A}", ErrorType::MissingSingleQuote);
        check_fail("'\\", ErrorType::InvalidEscapeSequence);
        check_fail("'\\\n", ErrorType::InvalidEscapeSequence);
        check_fail("'\\a", ErrorType::InvalidEscapeSequence);
        check_fail("'\\ab", ErrorType::InvalidEscapeSequence);
        check_fail("'\\u", ErrorType::InvalidUnicodeEscapeSequence);
        check_fail("'\\ub", ErrorType::InvalidUnicodeEscapeSequence);
        check_fail("'\\u{", ErrorType::InvalidUnicodeEscapeSequence);
        check_fail("'\\u{}", ErrorType::InvalidUnicodeEscapeSequence);
        check_fail("'\\u{A", ErrorType::InvalidUnicodeEscapeSequence);
        check_fail("'\\u{g}", ErrorType::InvalidUnicodeEscapeSequence);
    }

    /**  |> String Literals *********************************************************/

    #[test]
    fn lex_singleline_string_literal() {
        check_pass(r#""Hello!""#, TokenType::SinglelineStringLiteral);
        check_pass(r#""How are you?""#, TokenType::SinglelineStringLiteral);
        check_pass(r#""🙈🙉🙊""#, TokenType::SinglelineStringLiteral);
        check_pass(r#""this\n\t\"that\"""#, TokenType::SinglelineStringLiteral);
        check_pass(
            r#""\u{1F648}\u{1F649}\u{1F64A}""#,
            TokenType::SinglelineStringLiteral,
        );

        check_fail(r#"""#, ErrorType::NonTerminatingString);
        check_fail(r#""no closing quote"#, ErrorType::NonTerminatingString);
    }

    #[test]
    fn lex_multiline_string_literal() {
        check_pass(
            r#""""Triple double quotes let you
               create "multiline strings" which
               can have unescaped quotes and newlines.
               """"#,
            TokenType::MultilineStringLiteral,
        );

        check_fail(r#"""""#, ErrorType::NonTerminatingMultilineString);
        check_fail(
            r#""""no closing quote"#,
            ErrorType::NonTerminatingMultilineString,
        );
        check_fail(
            r#""""only one closing quote""#,
            ErrorType::NonTerminatingMultilineString,
        );
        check_fail(
            r#""""only two closing quotes"""#,
            ErrorType::NonTerminatingMultilineString,
        );
    }

    /**  |> Comments ****************************************************************/

    #[test]
    fn lex_singleline_comment() {
        check_pass("-- This is a line comment", TokenType::SinglelineComment);
    }

    #[test]
    fn lex_multiline_comment() {
        check_pass(
            r#"{- This is a multiline comment
                  which can span
                  multiple lines.
               -}"#,
            TokenType::MultilineComment,
        );
        check_pass(
            r#"{- A multiline comment
                  {- can be nested -}
                  {- multiple times. -}
               -}"#,
            TokenType::MultilineComment,
        );

        check_fail(
            r#"{- Delimiters must always
                  {- be balanced when using -}
                  {- multiline comments.
               "#,
            ErrorType::NonTerminatingMultilineComment,
        );
    }

    /**  |> Operators ***************************************************************/

    #[test]
    fn lex_single_character_operators() {
        check_pass("!", TokenType::CustomOperator);
        check_pass("%", TokenType::CustomOperator);
        check_pass("&", TokenType::CustomOperator);
        check_pass("*", TokenType::CustomOperator);
        check_pass("+", TokenType::CustomOperator);
        check_pass("-", TokenType::CustomOperator);
        check_pass("/", TokenType::CustomOperator);
        check_pass("<", TokenType::CustomOperator);
        check_pass(">", TokenType::CustomOperator);
        check_pass("?", TokenType::CustomOperator);
        check_pass("^", TokenType::CustomOperator);
    }

    #[test]
    fn lex_double_character_operators() {
        check_pass("|>", TokenType::CustomOperator);
        check_pass("<|", TokenType::CustomOperator);
        check_pass(":>", TokenType::CustomOperator);
        check_pass("<:", TokenType::CustomOperator);
    }

    /**  |> Reserved ****************************************************************/

    #[test]
    fn lex_reserved_symbols() {
        check_pass("\\", TokenType::Backslash);
        check_pass(":", TokenType::Colon);
        check_pass(",", TokenType::Comma);
        check_pass("=", TokenType::EqualsSign);
        check_pass("{", TokenType::LeftBrace);
        check_pass("[", TokenType::LeftBracket);
        check_pass("(", TokenType::LeftParenthesis);
        check_pass(".", TokenType::Period);
        check_pass("}", TokenType::RightBrace);
        check_pass("]", TokenType::RightBracket);
        check_pass(")", TokenType::RightParenthesis);
        check_pass("_", TokenType::Underscore);
        check_pass("|", TokenType::VerticalBar);
    }

    #[test]
    fn lex_reserved_operators() {
        check_pass("->", TokenType::FunctionArrow);
        check_pass("..", TokenType::Ellipsis);
    }

    #[test]
    fn lex_reserved_keywords() {
        check_pass("if", TokenType::IfKeyword);
        check_pass("then", TokenType::ThenKeyword);
        check_pass("else", TokenType::ElseKeyword);
        check_pass("case", TokenType::CaseKeyword);
        check_pass("of", TokenType::OfKeyword);
        check_pass("let", TokenType::LetKeyword);
        check_pass("in", TokenType::InKeyword);
        check_pass("infix", TokenType::InfixKeyword);
        check_pass("left", TokenType::LeftKeyword);
        check_pass("right", TokenType::RightKeyword);
        check_pass("non", TokenType::NonKeyword);
        check_pass("module", TokenType::ModuleKeyword);
        check_pass("import", TokenType::ImportKeyword);
        check_pass("exposing", TokenType::ExposingKeyword);
        check_pass("as", TokenType::AsKeyword);
        check_pass("where", TokenType::WhereKeyword);
        check_pass("type", TokenType::TypeKeyword);
        check_pass("alias", TokenType::AliasKeyword);
    }

    /**  |> Invalid Characters ******************************************************/

    #[test]
    fn lex_invalid_characters() {
        check_fail("#", ErrorType::InvalidNumberSign);
        check_fail("$", ErrorType::InvalidDollarSign);
        check_fail(";", ErrorType::InvalidSemicolon);
        check_fail("@", ErrorType::InvalidAtSign);
        check_fail("`", ErrorType::InvalidBacktick);
        check_fail("~", ErrorType::InvalidTilde);
    }

    /** ||> Helpers *****************************************************************/

    fn check_fail(text: &str, error_type: ErrorType) {
        let mut lexer = Lexer::new(text);

        match lexer.next_token_type() {
            Ok(_) => assert_eq!(1, 2),
            Err(error_type_) => {
                assert_eq!(error_type_, error_type);
            }
        }
    }

    fn check_pass(text: &str, token_type: TokenType) {
        let mut lexer = Lexer::new(text);

        match lexer.next_token_type() {
            Ok(token_type_) => {
                assert_eq!(token_type_, token_type);
            }
            Err(_) => assert_eq!(1, 2),
        }
    }
}
