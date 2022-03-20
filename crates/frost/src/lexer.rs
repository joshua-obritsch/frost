use logos::Logos;
use num_derive::{FromPrimitive, ToPrimitive};

#[derive(
    Clone, Copy, Debug, Eq, FromPrimitive, Hash, Logos, Ord, PartialEq, PartialOrd, ToPrimitive,
)]
pub(crate) enum SyntaxKind {
    // ------------------------------------------------------------------------
    // Keywords

    // If Expression
    #[token("if")]
    If,
    #[token("then")]
    Then,
    #[token("else")]
    Else,

    // Case Expression
    #[token("case")]
    Case,
    #[token("of")]
    Of,

    // Let Expression
    #[token("let")]
    Let,
    #[token("in")]
    In,

    // Infix Operator Declaration
    #[token("infix")]
    Infix,
    #[token("left")]
    Left,
    #[token("right")]
    Right,
    #[token("non")]
    Non,

    // Module Declaration
    #[token("module")]
    Module,
    #[token("import")]
    Import,
    #[token("exposing")]
    Exposing,
    #[token("as")]
    As,
    #[token("where")]
    Where,

    // Type Declaration
    #[token("type")]
    Type,
    #[token("alias")]
    Alias,

    // ------------------------------------------------------------------------
    // Symbols

    // Underscore
    #[token("_")]
    Underscore,

    // Open Square Bracket
    #[token("[")]
    LBracket,

    // Closed Square Bracket
    #[token("]")]
    RBracket,

    // Open Curly Bracket
    #[token("{")]
    LBrace,

    // Closed Curly Bracket
    #[token("}")]
    RBrace,

    // Open Parenthesis
    #[token("(")]
    LParen,

    // Closed Parenthesis
    #[token(")")]
    RParen,

    // Comma
    #[token(",")]
    Comma,

    // Double Dot
    #[token("..")]
    DoubleDot,

    // Arrow
    #[token("->")]
    Arrow,

    // Equals
    #[token("=")]
    Equals,

    // Dot
    #[token(".")]
    Dot,

    // Backslash
    #[token("\\")]
    Backslash,

    // Colon
    #[token(":")]
    Colon,

    // Vertical Pipe
    #[token("|")]
    Pipe,

    // ------------------------------------------------------------------------
    // Mathematical Operators

    // Addition Operator
    #[token("+")]
    Plus,

    // Subtraction Operator
    #[token("-")]
    Minus,

    // Multiplication Operator
    #[token("*")]
    Star,

    // Floating-point Division Operator
    #[token("/")]
    Slash,

    // Integer Division Operator
    #[token("//")]
    DoubleSlash,

    // Exponentiation Operator
    #[token("^")]
    Caret,

    // ------------------------------------------------------------------------
    // Comments

    // Line Comment
    #[regex(r#"\-\-[^\n]*"#)]
    LineComment,

    // Block comment
    #[token("{-", block_comment)]
    BlockComment,

    // ------------------------------------------------------------------------
    // Literals

    // Integer Literal
    #[regex(r#"[0-9][0-9_]*([eE][+]?[0-9][0-9_]*)?"#)]
    #[regex(r#"0[bB]_*[01][01_]*"#)]
    #[regex(r#"0[oO]_*[0-7][0-7_]*"#)]
    #[regex(r#"0[xX]_*[a-fA-F0-9][a-fA-F0-9_]*"#)]
    IntLit,

    // Floating-point Literal
    #[regex(r#"[0-9][0-9_]*\.[0-9][0-9_]*([eE][+-]?[0-9][0-9_]*)?"#)]
    FloatLit,

    // Character Literal
    #[regex(
        r#"'(\p{L}\p{M}*|\p{N}|\p{P}|\p{S}|\p{Z}|\\?.|\\u\{[a-fA-F0-9][a-fA-F0-9][a-fA-F0-9][a-fA-F0-9][a-fA-F0-9]?[a-fA-F0-9]?\})'"#
    )]
    CharLit,

    // String Literal
    #[regex(r#""(\\"|[^"\n])*""#)]
    #[regex(r#""""([^"]|"[^"]|""[^"])*""""#)]
    StrLit,

    // ------------------------------------------------------------------------
    // Miscellaneous

    // Identifier
    #[regex(r#"\p{XID_Start}\p{XID_Continue}*"#)]
    Ident,

    // Whitespace
    #[regex(r#"\s+"#)]
    Whitespace,

    // Error
    #[error]
    Error,

    // Root
    Root,

    // Binary Expression
    BinaryExpr,

    // Prefix Expression
    PrefixExpr,

    // Parentheses Expression
    ParenExpr,

    // Variable Reference
    VariableRef,

    // Literal
    Literal,
}

impl SyntaxKind {
    pub(crate) fn is_trivia(self) -> bool {
        matches!(
            self,
            Self::Whitespace | Self::LineComment | Self::BlockComment,
        )
    }
}

pub(crate) struct Lexer<'a> {
    inner: logos::Lexer<'a, SyntaxKind>,
}

impl<'a> Lexer<'a> {
    pub(crate) fn new(input: &'a str) -> Self {
        Self {
            inner: SyntaxKind::lexer(input),
        }
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Lexeme<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let kind = self.inner.next()?;
        let text = self.inner.slice();

        Some(Self::Item { kind, text })
    }
}

#[derive(Debug, PartialEq)]
pub(crate) struct Lexeme<'a> {
    pub(crate) kind: SyntaxKind,
    pub(crate) text: &'a str,
}

fn block_comment(lex: &mut logos::Lexer<SyntaxKind>) -> Option<()> {
    let mut counter = 1;

    while counter > 0 {
        let open = lex.remainder().find("{-");
        let closed = lex.remainder().find("-}")?;

        match open {
            Some(open) => {
                if open < closed {
                    lex.bump(open + 2);
                    counter += 1;
                } else {
                    lex.bump(closed + 2);
                    counter -= 1;
                }
            }
            None => {
                lex.bump(closed + 2);
                counter -= 1;
            }
        }
    }

    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(input: &str, kind: SyntaxKind) {
        let mut lexer = Lexer::new(input);

        assert_eq!(lexer.next(), Some(Lexeme { kind, text: input }));
    }

    #[test]
    fn lex_line_comment() {
        check("-- a single-line comment", SyntaxKind::LineComment);
    }

    #[test]
    fn lex_block_comment() {
        check(
            r#"{- a multi-line comment
                  {- can be nested -}
               -}"#,
            SyntaxKind::BlockComment,
        );
    }

    #[test]
    fn lex_integer_literal() {
        check("0", SyntaxKind::IntLit);
        check("42", SyntaxKind::IntLit);
        check("9000", SyntaxKind::IntLit);
        check("12_000", SyntaxKind::IntLit);
        check("5e3", SyntaxKind::IntLit);
        check("235e+12", SyntaxKind::IntLit);
        check("0b10101010", SyntaxKind::IntLit);
        check("0b_0101_0101", SyntaxKind::IntLit);
        check("0o537", SyntaxKind::IntLit);
        check("0o_265_103", SyntaxKind::IntLit);
        check("0xFF", SyntaxKind::IntLit);
        check("0x00_0A", SyntaxKind::IntLit);
    }

    #[test]
    fn lex_floating_point_literal() {
        check("3.14", SyntaxKind::FloatLit);
        check("0.123_456", SyntaxKind::FloatLit);
        check("6.022e23", SyntaxKind::FloatLit);
        check("6.022e+23", SyntaxKind::FloatLit);
        check("1.602e-19", SyntaxKind::FloatLit);
    }

    #[test]
    fn lex_character_literal() {
        check(r#"'a'"#, SyntaxKind::CharLit);
        check(r#"'0'"#, SyntaxKind::CharLit);
        check(r#"'Z'"#, SyntaxKind::CharLit);
        check(r#"'"'"#, SyntaxKind::CharLit);
        check(r#"'Σ'"#, SyntaxKind::CharLit);
        check(r#"'🙈'"#, SyntaxKind::CharLit);
        check(r#"'\t'"#, SyntaxKind::CharLit);
        check(r#"'\"'"#, SyntaxKind::CharLit);
        check(r#"'\''"#, SyntaxKind::CharLit);
        check(r#"'\u{1F648}'"#, SyntaxKind::CharLit);
    }

    #[test]
    fn lex_string_literal() {
        check(r#""Hello!""#, SyntaxKind::StrLit);
        check(r#""How are you?""#, SyntaxKind::StrLit);
        check(r#""🙈🙉🙊""#, SyntaxKind::StrLit);
        check(r#""this\n\t\"that\"""#, SyntaxKind::StrLit);
        check(r#""\u{1F648}\u{1F649}\u{1F64A}""#, SyntaxKind::StrLit);
        check(
            r#""""Triple double quotes let you
               create "multiline strings" which
               can have unescaped quotes and newlines.
               """"#,
            SyntaxKind::StrLit,
        );
    }

    #[test]
    fn lex_identifier() {
        check("a", SyntaxKind::Ident);
        check("identifier", SyntaxKind::Ident);
    }

    #[test]
    fn lex_whitespace() {
        check("   ", SyntaxKind::Whitespace);
        check("  \n ", SyntaxKind::Whitespace);
    }
}
