use crate::u8::*;
use indoc::indoc;
use std::fmt;
use std::str;

/// Represents a lexical error.
pub struct LexicalError<'a> {
    pub error_type: ErrorType,
    pub line_number: usize,
    pub line_text: &'a [u8],
    pub token_start: usize,
    pub token_end: usize,
}

impl<'a> fmt::Display for LexicalError<'a> {
    /// Formats a lexical error.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let error = Error::from_type(&self.error_type);
        let line_text = self.line_text.to_string();
        let indent = self.line_number.to_string().len() + 2;
        let offset = indent
            + match error.underline_type {
                UnderlineType::Character => self.token_end,
                UnderlineType::Stripped => self.token_start + 1,
                UnderlineType::Token => self.token_start,
                UnderlineType::Fixed(_, offset) => self.token_start + offset,
            };
        let repeat = match error.underline_type {
            UnderlineType::Character => 1,
            UnderlineType::Stripped => self.token_end - self.token_start - 1,
            UnderlineType::Token => self.token_end - self.token_start + 1,
            UnderlineType::Fixed(length, _) => length,
        };

        writeln!(f, "-- {:-<77}\n", format!("{} ", error.header))?;
        writeln!(f, "{}", error.problem)?;
        writeln!(f, "{}| {}", self.line_number, line_text)?;

        // Draws the underline.
        writeln!(
            f,
            "{}{}",
            (0..offset).map(|_| " ").collect::<String>(),
            (0..repeat).map(|_| "^").collect::<String>(),
        )?;

        write!(f, "{}", error.suggestion)?;

        Ok(())
    }
}

/// A lexical error.
struct Error {
    /// Describes the type of error.
    header: &'static str,

    /// Describes the problem.
    problem: &'static str,

    /// Gives some suggestions for fixing the error.
    suggestion: &'static str,

    /// Determines how the error is underlined.
    underline_type: UnderlineType,
}

impl Error {
    /// Generates an error from an error type.
    fn from_type(error_type: &ErrorType) -> Error {
        match error_type {
            /* Invalid Numbers **************************************************************/
            ErrorType::InvalidBinary => Error {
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
            ErrorType::InvalidOctal => Error {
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
            ErrorType::InvalidHexadecimal => Error {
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
            ErrorType::InvalidInteger => Error {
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
            ErrorType::InvalidFloat => Error {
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
            ErrorType::InvalidNumberSign => Error {
                header: "INVALID CHARACTER",
                problem: indoc! {r#"
                    An invalid character was encountered on the following line:
                "#},
                suggestion: indoc! {r#"
                    Try removing the number sign as it is not syntactically valid in Frost.
                "#},
                underline_type: UnderlineType::Character,
            },
            ErrorType::InvalidDollarSign => Error {
                header: "INVALID CHARACTER",
                problem: indoc! {r#"
                    An invalid character was encountered on the following line:
                "#},
                suggestion: indoc! {r#"
                    Try removing the dollar sign as it is not syntactically valid in Frost.
                "#},
                underline_type: UnderlineType::Character,
            },
            ErrorType::InvalidSemicolon => Error {
                header: "INVALID CHARACTER",
                problem: indoc! {r#"
                    An invalid character was encountered on the following line:
                "#},
                suggestion: indoc! {r#"
                    Try removing the semicolon as it is not syntactically valid in Frost.
                "#},
                underline_type: UnderlineType::Character,
            },
            ErrorType::InvalidAtSign => Error {
                header: "INVALID CHARACTER",
                problem: indoc! {r#"
                    An invalid character was encountered on the following line:
                "#},
                suggestion: indoc! {r#"
                    Try removing the at sign as it is not syntactically valid in Frost.
                "#},
                underline_type: UnderlineType::Character,
            },
            ErrorType::InvalidBacktick => Error {
                header: "INVALID CHARACTER",
                problem: indoc! {r#"
                    An invalid character was encountered on the following line:
                "#},
                suggestion: indoc! {r#"
                    Try removing the backtick as it is not syntactically valid in Frost.
                "#},
                underline_type: UnderlineType::Character,
            },
            ErrorType::InvalidTilde => Error {
                header: "INVALID CHARACTER",
                problem: indoc! {r#"
                    An invalid character was encountered on the following line:
                "#},
                suggestion: indoc! {r#"
                    Try removing the tilde as it is not syntactically valid in Frost.
                "#},
                underline_type: UnderlineType::Character,
            },
            ErrorType::InvalidCharacter => Error {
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
            ErrorType::EmptyCharacter => Error {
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
            ErrorType::MissingSingleQuote => Error {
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
            ErrorType::InvalidEscapeSequence => Error {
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
            ErrorType::InvalidUnicodeEscapeSequence => Error {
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
            ErrorType::NonTerminatingMultilineComment => Error {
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
            ErrorType::NonTerminatingString => Error {
                header: "NON-TERMINATING STRING",
                problem: indoc! {r#"
                    An invalid single-line string was encountered on the following line:
                "#},
                suggestion: indoc! {r#"
                    Try adding a closing single quote (") to signify the end of the string.
                "#},
                underline_type: UnderlineType::Character,
            },
            ErrorType::NonTerminatingMultilineString => Error {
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
    Character,
    Stripped,
    Token,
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
