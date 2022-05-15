use std::fmt;
use std::str;

pub struct LexicalError<'a> {
    pub error_type: ErrorType,
    pub line_number: usize,
    pub line_offset: usize,
    pub line_text: &'a [u8],
}

impl<'a> fmt::Display for LexicalError<'a> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let (header, explanation, suggestion) = self.error_type.separate();
        let line_text = str::from_utf8(self.line_text).unwrap().to_string();
        let offset = self.line_number.to_string().len() + self.line_offset + 2;

        writeln!(f, "-- {:-<77}", header)?;
        writeln!(f, "{}\n", explanation)?;
        writeln!(f, "{}| {}", self.line_number, line_text)?;
        write!(f, "{}^", (0..offset).map(|_| " ").collect::<String>())?;
        write!(f, "{}", suggestion)?;

        Ok(())
    }
}

pub enum ErrorType {
    MissingSingleQuote,
    TODO,
}

impl ErrorType {
    fn separate(&self) -> (&str, &str, &str) {
        match self {
            ErrorType::MissingSingleQuote => (
                "MISSING SINGLE QUOTE ",
                r#"
I thought I was parsing a character, but I got to the end of the line without
seeing the closing single quote:"#,
                r#"
Add a closing single quote here!
"#,
            ),
            ErrorType::TODO => ("TODO ", "TODO ", "TODO "),
        }
    }
}
