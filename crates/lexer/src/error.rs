use crate::u8::*;
use indoc::indoc;
use std::fmt;
use std::str;

/// A lexical error.
pub struct LexicalError<'a> {
    /// The type of lexical error.
    pub error_type: ErrorType,

    /// The line number on which the error occurred.
    pub line_number: usize,

    /// The text of the line on which the error occurred.
    pub line_text: &'a [u8],

    /// The offset to the start of the token relative to the start of the line.
    pub token_start: usize,

    /// The offset to the end of the token relative to the start of the line.
    pub token_end: usize,
}

impl<'a> fmt::Display for LexicalError<'a> {
    /// Formats a lexical error.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let error = ErrorMessage::from_type(&self.error_type);
        let line_text = self.line_text.to_string();
        let indent = self.line_number.to_string().len() + 2;
        let offset = indent
            + match error.underline_type {
                UnderlineType::Character => self.token_end,
                UnderlineType::Token => self.token_start,
                UnderlineType::Stripped => self.token_start + 1,
                UnderlineType::Fixed(_, offset) => self.token_start + offset,
            };
        let repeat = match error.underline_type {
            UnderlineType::Character => 1,
            UnderlineType::Token => self.token_end - self.token_start + 1,
            UnderlineType::Stripped => self.token_end - self.token_start - 1,
            UnderlineType::Fixed(length, _) => length,
        };

        // Outputs header.
        writeln!(f, "-- {:-<77}\n", format!("{} ", error.header))?;

        // Outputs problem.
        writeln!(f, "{}", error.problem)?;

        // Outputs line number and line text where error occurred.
        writeln!(f, "{}| {}", self.line_number, line_text)?;

        // Outputs underline.
        writeln!(
            f,
            "{}{}",
            (0..offset).map(|_| " ").collect::<String>(),
            (0..repeat).map(|_| "^").collect::<String>(),
        )?;

        // Outputs suggestion.
        write!(f, "{}", error.suggestion)?;

        Ok(())
    }
}

/// A lexical error message.
struct ErrorMessage {
    /// Describes the type of error.
    header: &'static str,

    /// Describes the problem.
    problem: &'static str,

    /// Gives a suggestion for fixing the error.
    suggestion: &'static str,

    /// Determines how the error is underlined.
    underline_type: UnderlineType,
}

impl ErrorMessage {
    /// Generates an error from an error type.
    fn from_type(error_type: &ErrorType) -> ErrorMessage {
        match error_type {
            /* Invalid Numbers **************************************************************/
            ErrorType::InvalidBinary => ErrorMessage {
                header: "INVALID BINARY",
                problem: indoc! {r#"
                    An invalid binary literal was encountered on the following line:
                "#},
                suggestion: indoc! {r#"
                    A binary literal must match the following regular expression:

                        - 0[Bb][01][01_]*

                    Here are some examples of valid binary literals:

                        - 0b10101010
                        - 0B00001111
                        - 0b0101_0101
                        - 0B1111_0000
                "#},
                underline_type: UnderlineType::Token,
            },
            ErrorType::InvalidOctal => ErrorMessage {
                header: "INVALID OCTAL",
                problem: indoc! {r#"
                    An invalid octal literal was encountered on the following line:
                "#},
                suggestion: indoc! {r#"
                    An octal literal must match the following regular expression:

                        - 0[Oo][0-7][0-7_]*

                    Here are some examples of valid octal literals:

                        - 0o012345
                        - 0O765432
                        - 0o012_345
                        - 0O765_432
                "#},
                underline_type: UnderlineType::Token,
            },
            ErrorType::InvalidHexadecimal => ErrorMessage {
                header: "INVALID HEXADECIMAL",
                problem: indoc! {r#"
                    An invalid hexadecimal literal was encountered on the following line:
                "#},
                suggestion: indoc! {r#"
                    A hexadecimal literal must match the following regular expression:

                        - 0[Xx][0-9A-Fa-f][0-9A-Fa-f_]*

                    Here are some examples of valid hexadecimal literals:

                        - 0xcf73
                        - 0X874b5ea6
                        - 0x62_c4
                        - 0X286d_173f
                "#},
                underline_type: UnderlineType::Token,
            },
            ErrorType::InvalidInteger => ErrorMessage {
                header: "INVALID INTEGER",
                problem: indoc! {r#"
                    An invalid integer literal was encountered on the following line:
                "#},
                suggestion: indoc! {r#"
                    An integer literal must match the following regular expression:

                        - [0-9][0-9_]*([Ee]\+?[0-9]+)?

                    Here are some examples of valid integer literals:

                        - 42
                        - 19_000
                        - 87e4
                        - 32E+7
                "#},
                underline_type: UnderlineType::Token,
            },
            ErrorType::InvalidFloat => ErrorMessage {
                header: "INVALID FLOAT",
                problem: indoc! {r#"
                    An invalid floating-point literal was encountered on the following line:
                "#},
                suggestion: indoc! {r#"
                    A floating-point literal must match the following regular expression:

                        - [0-9][0-9_]*\.[0-9][0-9_]*([Ee][+\-]?[0-9]+)?

                    Here are some examples of valid floating-point literals:

                        - 3.14
                        - 16.72_043
                        - 11.73e5
                        - 1.973_482E-5
                "#},
                underline_type: UnderlineType::Token,
            },
            /* Invalid Characters ***********************************************************/
            ErrorType::InvalidNumberSign => ErrorMessage {
                header: "INVALID CHARACTER",
                problem: indoc! {r#"
                    An invalid character was encountered on the following line:
                "#},
                suggestion: indoc! {r#"
                    Try removing the number sign as it is not syntactically valid in Frost.
                "#},
                underline_type: UnderlineType::Character,
            },
            ErrorType::InvalidDollarSign => ErrorMessage {
                header: "INVALID CHARACTER",
                problem: indoc! {r#"
                    An invalid character was encountered on the following line:
                "#},
                suggestion: indoc! {r#"
                    Try removing the dollar sign as it is not syntactically valid in Frost.
                "#},
                underline_type: UnderlineType::Character,
            },
            ErrorType::InvalidSemicolon => ErrorMessage {
                header: "INVALID CHARACTER",
                problem: indoc! {r#"
                    An invalid character was encountered on the following line:
                "#},
                suggestion: indoc! {r#"
                    Try removing the semicolon as it is not syntactically valid in Frost.
                "#},
                underline_type: UnderlineType::Character,
            },
            ErrorType::InvalidAtSign => ErrorMessage {
                header: "INVALID CHARACTER",
                problem: indoc! {r#"
                    An invalid character was encountered on the following line:
                "#},
                suggestion: indoc! {r#"
                    Try removing the at sign as it is not syntactically valid in Frost.
                "#},
                underline_type: UnderlineType::Character,
            },
            ErrorType::InvalidBacktick => ErrorMessage {
                header: "INVALID CHARACTER",
                problem: indoc! {r#"
                    An invalid character was encountered on the following line:
                "#},
                suggestion: indoc! {r#"
                    Try removing the backtick as it is not syntactically valid in Frost.
                "#},
                underline_type: UnderlineType::Character,
            },
            ErrorType::InvalidTilde => ErrorMessage {
                header: "INVALID CHARACTER",
                problem: indoc! {r#"
                    An invalid character was encountered on the following line:
                "#},
                suggestion: indoc! {r#"
                    Try removing the tilde as it is not syntactically valid in Frost.
                "#},
                underline_type: UnderlineType::Character,
            },
            ErrorType::InvalidCharacter => ErrorMessage {
                header: "INVALID CHARACTER",
                problem: indoc! {r#"
                    An invalid character was encountered on the following line:
                "#},
                suggestion: indoc! {r#"
                    Try removing the character as it is not syntactically valid in Frost.
                "#},
                underline_type: UnderlineType::Character,
            },
            /* Invalid Character Literals ***************************************************/
            ErrorType::EmptyCharacter => ErrorMessage {
                header: "EMPTY CHARACTER",
                problem: indoc! {r#"
                    An invalid character literal was encountered on the following line:
                "#},
                suggestion: indoc! {r#"
                    Try adding a character between the single quotes as empty character literals are
                    not syntactically valid in Frost.
                "#},
                underline_type: UnderlineType::Token,
            },
            ErrorType::MissingSingleQuote => ErrorMessage {
                header: "MISSING SINGLE QUOTE",
                problem: indoc! {r#"
                    An invalid character literal was encountered on the following line:
                "#},
                suggestion: indoc! {r#"
                    Try adding a closing single quote (') to signify the end of the character
                    literal.
                "#},
                underline_type: UnderlineType::Character,
            },
            ErrorType::InvalidEscapeSequence => ErrorMessage {
                header: "INVALID ESCAPE",
                problem: indoc! {r#"
                    An invalid escape sequence was encountered on the following line:
                "#},
                suggestion: indoc! {r#"
                    Aside from Unicode escape sequences, only the following escape sequences are
                    permitted in character literals:

                        - \t
                        - \n
                        - \r
                        - \"
                        - \'
                        - \\

                    Here are some examples of Unicode escape sequences:

                        - \u{0046}
                        - \u{1D19}
                        - \u{d8}
                        - \u{24}
                        - \u{271d}
                "#},
                underline_type: UnderlineType::Fixed(2, 1),
            },
            ErrorType::InvalidUnicodeEscapeSequence => ErrorMessage {
                header: "INVALID UNICODE ESCAPE",
                problem: indoc! {r#"
                    An invalid Unicode escape sequences was encountered on the following line:
                "#},
                suggestion: indoc! {r#"
                    A Unicode escape sequence must match the following regular expression:

                        - \\u{[0-9A-Fa-f]+}

                    Here are some examples of valid Unicode escapes:

                        - \u{0046}
                        - \u{1D19}
                        - \u{d8}
                        - \u{24}
                        - \u{271d}
                "#},
                underline_type: UnderlineType::Stripped,
            },
            /* Invalid Comments *************************************************************/
            ErrorType::NonTerminatingMultilineComment => ErrorMessage {
                header: "NON-TERMINATING COMMENT",
                problem: indoc! {r#"
                    A non-terminating multiline comment was encountered on the following line:
                "#},
                suggestion: indoc! {r#"
                    Try adding a closing delimiter (-}) to signify the end of the multiline comment.
                "#},
                underline_type: UnderlineType::Fixed(2, 0),
            },
            /* Invalid Strings **************************************************************/
            ErrorType::NonTerminatingString => ErrorMessage {
                header: "NON-TERMINATING STRING",
                problem: indoc! {r#"
                    An invalid single-line string was encountered on the following line:
                "#},
                suggestion: indoc! {r#"
                    Try adding a closing single quote (") to signify the end of the string.
                "#},
                underline_type: UnderlineType::Character,
            },
            ErrorType::NonTerminatingMultilineString => ErrorMessage {
                header: "NON-TERMINATING STRING",
                problem: indoc! {r#"
                    An invalid multiline string was encountered on the following line:
                "#},
                suggestion: indoc! {r#"
                    Try adding closing single quotes (""") to signify the end of the string.
                "#},
                underline_type: UnderlineType::Fixed(3, 0),
            },
        }
    }
}

/// Represents how an error is underlined.
enum UnderlineType {
    /// Underlines the last character parsed by the scanner.
    Character,

    /// Underlines the last token parsed by the scanner.
    Token,

    /// Underlines the last token parsed by the scanner without the delimiters.
    Stripped,

    /// Underlines a fixed number of characters based on a length and offset.
    Fixed(usize, usize),
}

/// Represents an error type.
#[derive(Debug, PartialEq)]
pub enum ErrorType {
    /** ||> Invalid Numbers *********************************************************/

    /// Indicates the use of an invalid binary literal.
    InvalidBinary,

    /// Indicates the use of an invalid octal literal.
    InvalidOctal,

    /// Indicates the use of an invalid hexadecimal literal.
    InvalidHexadecimal,

    /// Indicates the use of an invalid integer literal.
    InvalidInteger,

    /// Indicates the use of an invalid floating-point literal.
    InvalidFloat,

    /** ||> Invalid Characters ******************************************************/

    /// Indicates the use of the number sign '#'.
    InvalidNumberSign,

    /// Indicates the use of the dollar sign '$'.
    InvalidDollarSign,

    /// Indicates the use of the semicolon ';'.
    InvalidSemicolon,

    /// Indicates the use of the at sign '@'.
    InvalidAtSign,

    /// Indicates the use of the backtick '`'.
    InvalidBacktick,

    /// Indicates the use of the tilde '~'.
    InvalidTilde,

    /// Indicates the use of an invalid character.
    InvalidCharacter,

    /** ||> Invalid Character Literals **********************************************/

    /// Indicates the use of an empty character literal.
    EmptyCharacter,

    /// Indicates a character literal is missing a closing single quote.
    MissingSingleQuote,

    /// Indicates an unknown character escape is used in a character literal.
    InvalidEscapeSequence,

    /// Indicates a unicode escape sequence in a character literal is malformed.
    InvalidUnicodeEscapeSequence,

    /** ||> Invalid Comments ********************************************************/

    /// Indicates the use of a non-terminating comment.
    NonTerminatingMultilineComment,

    /** ||> Invalid Strings *********************************************************/

    /// Indicates the use of a non-terminating single-line string.
    NonTerminatingString,

    /// Indicates the use of a non-terminating multiline string.
    NonTerminatingMultilineString,
}
