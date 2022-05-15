use std::fmt;
use std::str;

pub struct LexicalError<'a> {
    pub error_type: ErrorType,
    pub line_number: usize,
    pub line_text: &'a [u8],
    pub token_start: usize,
    pub token_end: usize,
}

impl<'a> fmt::Display for LexicalError<'a> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let error = Error::from_type(&self.error_type);
        let line_text = str::from_utf8(self.line_text).unwrap().to_string();
        let offset = match error.underline_type {
            UnderlineType::Character => self.line_number.to_string().len() + self.token_end + 2,
            UnderlineType::Token => self.line_number.to_string().len() + self.token_start + 2,
        };
        let repeat = match error.underline_type {
            UnderlineType::Character => 1,
            UnderlineType::Token => self.token_end - self.token_start,
        };

        writeln!(f, "-- {:-<77}", error.header)?;
        writeln!(f, "{}\n", error.problem)?;
        writeln!(f, "{}| {}", self.line_number, line_text)?;

        write!(
            f,
            "{}{}",
            (0..offset).map(|_| " ").collect::<String>(),
            (0..repeat).map(|_| "^").collect::<String>(),
        )?;

        write!(f, "{}", error.suggestion)?;

        Ok(())
    }
}

struct Error {
    header: &'static str,
    problem: &'static str,
    suggestion: &'static str,
    underline_type: UnderlineType,
}

impl Error {
    fn from_type(error_type: &ErrorType) -> Error {
        match error_type {
            ErrorType::EndlessComment => Error {
                header: "ENDLESS COMMENT ",
                problem: r#"
I cannot find the end of this multiline comment:"#,
                suggestion: r#"
Add a -} somewhere after this to end the comment.

Hint: Multiline comments can be nested in Frost, so {- {- -} -} is a comment
that happens to contain another comment. Like parentheses and curly braces, the
start and end markers must always be balanced. Maybe that is the problem?"#,
                underline_type: UnderlineType::Token,
            },
            ErrorType::MissingSingleQuote => Error {
                header: "MISSING SINGLE QUOTE ",
                problem: r#"
I thought I was parsing a character, but I got to the end of the line without
seeing the closing single quote:"#,
                suggestion: r#"
Add a closing single quote here!"#,
                underline_type: UnderlineType::Character,
            },
            ErrorType::TODO => Error {
                header: "TODO ",
                problem: "TODO ",
                suggestion: "TODO ",
                underline_type: UnderlineType::Character,
            },
        }
    }
}

enum UnderlineType {
    Character,
    Token,
}

pub enum ErrorType {
    EndlessComment,
    MissingSingleQuote,
    TODO,
}
