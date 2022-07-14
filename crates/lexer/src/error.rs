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
    header: &'static str,
    problem: &'static str,
    suggestion: &'static str,
    underline_type: UnderlineType,
}

impl Error {
    /// Generates an error from an error type.
    fn from_type(error_type: &ErrorType) -> Error {
        match error_type {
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
            ErrorType::UnexpectedCharacter => Error {
                header: "UNEXPECTED CHARACTER",
                problem: indoc! {r#"
                    I got stuck on this character:
                "#},
                suggestion: indoc! {r#"
                    It it not used for anything in Frost syntax. It is used for multiline strings in
                    some languages though, so if you want a string that spans multiple lines, you
                    can use Frost's multiline string syntax like this:

                        """
                        # Multiline Strings

                        - start with triple double quotes
                        - write whatever you want
                        - no need to escape newlines or double quotes
                        - end with triple double quotes
                        """

                    Otherwise I do not know what is going on! Try removing the character?
                "#},
                underline_type: UnderlineType::Character,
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
    BadUnicodeEscape,
    EndlessComment,
    MissingSingleQuote,
    NeedsDoubleQuotes,
    UnknownEscape,
    UnexpectedCharacter,
    WeirdNumber(&'a [u8]),
    TODO,
}
