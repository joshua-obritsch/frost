use crate::u8::*;
use indoc::indoc;
use std::fmt;
use std::str;

/// Represents a lexical error.
pub struct LexicalError<'a> {
    pub error_type: ErrorType<'a>,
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

        match self.error_type {
            ErrorType::WeirdNumber(token) => {
                write!(
                    f,
                    "{}",
                    str::replace(error.suggestion, "{}", token.to_string()),
                )?;
            }
            _ => write!(f, "{}", error.suggestion)?,
        }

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
            /* Invalid Characters ***********************************************************/
            ErrorType::InvalidNumberSign => Error {
                header: "INVALID CHARACTER",
                problem: indoc! {r#"
                    An invalid character was encountered on the following line:
                "#},
                suggestion: indoc! {r#"
                    Try removing the number sign as it is not syntactically valid in Frost.

                    A variety of other languages such as Python and Ruby use it to start a comment.
                    You can do this in Frost with the following syntax:

                        -- This is a single-line comment.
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

                    A variety of other languages such as PHP and JavaScript use it in variable
                    names. A valid variable name in Frost, however, must begin with a lowercase
                    letter (a-z) and may optionally be followed by the following characters:

                        - Uppercase letters (A-Z)
                        - Lowercase letters (a-z)
                        - Digits (0-9)
                        - Underscores (_)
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

                    Many imperative and object-oriented languages such as C and Java use semicolons
                    to terminate a statement. Due to the way in which effects are managed in Frost,
                    there is no need for semicolons.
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

                    Some languages such as JavaScript use the backtick for multiline strings. You
                    can do this in Frost with the following syntax:

                        """
                        A multiline string must be delimited by triple double quotes
                        and can span multiple lines.
                        """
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
            ErrorType::BadUnicodeEscape => Error {
                header: "BAD UNICODE ESCAPE",
                problem: indoc! {r#"
                    I ran into an invalid Unicode escape:
                "#},
                suggestion: indoc! {r#"
                    Here are some examples of valid Unicode escapes:

                        \u{0041}
                        \u{03BB}
                        \u{6728}
                        \u{1F60A}

                    Notice that the code point is always surrounded by curly braces. Maybe you are
                    missing the opening or closing curly brace?
                "#},
                underline_type: UnderlineType::Stripped,
            },
            ErrorType::EndlessComment => Error {
                header: "ENDLESS COMMENT",
                problem: indoc! {r#"
                    I cannot find the end of this multiline comment:
                "#},
                suggestion: indoc! {r#"
                    Add a -} somewhere after this to end the comment.

                    Hint: Multiline comments can be nested in Frost, so {- {- -} -} is a comment
                    that happens to contain another comment. Like parentheses and curly braces, the
                    start and end markers must always be balanced. Maybe that is the problem?
                "#},
                underline_type: UnderlineType::Fixed(2, 0),
            },
            ErrorType::EndlessString => Error {
                header: "ENDLESS STRING",
                problem: indoc! {r#"
                    I got to the end of the line without seeing the closing double quote:
                "#},
                suggestion: indoc! {r#"
                    Strings look like "this" with double quotes of each end. Is the closing double
                    quote missing in your code?

                    Note: For a string that spans multiple lines, you can use the multi-line string
                    syntax like this:

                        """
                        # Multi-line Strings

                        - start with tripple double quotes
                        - write whatever you want
                        - no need to escape newlines or double quotes
                        - end with triple double quotes
                        """
                "#},
                underline_type: UnderlineType::Character,
            },
            ErrorType::EndlessStringBlock => Error {
                header: "ENDLESS STRING",
                problem: indoc! {r#"
                    I cannot find the end of this multi-line string:
                "#},
                suggestion: indoc! {r#"
                    Add a """ somewhere after this to end the string.

                    Note: Here is a valid multi-line string for reference:

                        """
                        # Multi-line Strings

                        - start with tripple double quotes
                        - write whatever you want
                        - no need to escape newlines or double quotes
                        - end with triple double quotes
                        """
                "#},
                underline_type: UnderlineType::Fixed(3, 0),
            },
            ErrorType::MissingSingleQuote => Error {
                header: "MISSING SINGLE QUOTE",
                problem: indoc! {r#"
                    I thought I was parsing a character, but I got to the end of the line without
                    seeing the closing single quote:
                "#},
                suggestion: indoc! {r#"
                    Add a closing single quote here!
                "#},
                underline_type: UnderlineType::Character,
            },
            ErrorType::NeedsDoubleQuotes => Error {
                header: "NEEDS DOUBLE QUOTES",
                problem: indoc! {r#"
                    The following string uses single quotes:
                "#},
                suggestion: indoc! {r#"
                    Please switch to double quotes instead:

                        'this' => "this"

                    Note: Frost uses double quotes for strings like "hello", whereas it uses single
                    quotes for individual characters like 'a' and 'ø'. This distinction helps with
                    code like (String.any (\c -> c == 'X') "90210") where you are inspecting
                    individual characters.
                "#},
                underline_type: UnderlineType::Token,
            },
            ErrorType::UnknownEscape => Error {
                header: "UNKNOWN ESCAPE",
                problem: indoc! {r#"
                    Backslashes always start escaped characters, but I do not recognize this one:
                "#},
                suggestion: indoc! {r#"
                    Valid escape characters include:

                        \n
                        \r
                        \t
                        \"
                        \'
                        \\
                        \u{003D}

                    Do you want one of those instead? Maybe you need \\ to escape a backslash?

                    Note: The last style lets you encode ANY character by its Unicode code point.
                    That means \u{0009} and \t are the same. You can use that style for anything
                    not covered by the other six escapes!
                "#},
                underline_type: UnderlineType::Fixed(2, 1),
            },
            ErrorType::WeirdNumber(_) => Error {
                header: "WEIRD NUMBER",
                problem: indoc! {r#"
                    Numbers cannot end with a dot like this:
                "#},
                suggestion: indoc! {r#"
                    Switching to {} or {}.0 will work though!
                "#},
                underline_type: UnderlineType::Character,
            },
            ErrorType::WeirdNumberFormat => Error {
                header: "WEIRD NUMBER",
                problem: indoc! {r#"
                    I thought I was reading a number, but I ran into some weird stuff here:
                "#},
                suggestion: indoc! {r#"
                    I recognize numbers in the following formats:

                        42
                        3.14
                        6.022e23
                        0x002B

                    So is there a way to write it like one of those?
                "#},
                underline_type: UnderlineType::Character,
            },
            ErrorType::TODO => Error {
                header: "TODO",
                problem: "TODO",
                suggestion: "TODO",
                underline_type: UnderlineType::Character,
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
pub enum ErrorType<'a> {
    /** ||> Invalid Characters ******************************************************/

    /// Indicates that the number sign '#' was used.
    InvalidNumberSign,

    /// Indicates that the dollar sign '$' was used.
    InvalidDollarSign,

    /// Indicates that the semicolon ';' was used.
    InvalidSemicolon,

    /// Indicates that the at sign '@' was used.
    InvalidAtSign,

    /// Indicates that the backtick '`' was used.
    InvalidBacktick,

    /// Indicates that the tilde '~' was used.
    InvalidTilde,
    BadUnicodeEscape,
    EndlessComment,
    EndlessString,
    EndlessStringBlock,
    MissingSingleQuote,
    NeedsDoubleQuotes,
    UnknownEscape,
    WeirdNumber(&'a [u8]),
    WeirdNumberFormat,
    TODO,
}
