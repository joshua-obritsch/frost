use logos::Logos;
use num_derive::{FromPrimitive, ToPrimitive};
use std::fmt;

#[derive(
    Clone, Copy, Debug, Eq, FromPrimitive, Hash, Logos, Ord, PartialEq, PartialOrd, ToPrimitive,
)]
pub enum TokenKind {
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

    // Arrow
    #[token("->")]
    Arrow,

    // Equals
    #[token("=")]
    Equals,

    // Backslash
    #[token("\\")]
    Backslash,

    // Colon
    #[token(":")]
    Colon,

    // Dot
    #[token(".")]
    Dot,

    // Double Dot
    #[token("..")]
    DoubleDot,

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

    // Infix Expression
    InfixExpr,

    // Prefix Expression
    PrefixExpr,

    // Parentheses Expression
    ParenExpr,

    // Variable Definition
    VariableDef,

    // Variable Reference
    VariableRef,

    // Literal
    Literal,
}

impl TokenKind {
    pub fn is_trivia(self) -> bool {
        matches!(
            self,
            Self::Whitespace | Self::LineComment | Self::BlockComment,
        )
    }
}

impl fmt::Display for TokenKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::If => "'if'",
            Self::Then => "'then'",
            Self::Else => "'else'",
            Self::Case => "'case'",
            Self::Of => "'of'",
            Self::Let => "'let'",
            Self::In => "'in'",
            Self::Infix => "'infix'",
            Self::Left => "'left'",
            Self::Right => "'right'",
            Self::Non => "'non'",
            Self::Module => "'module'",
            Self::Import => "'import'",
            Self::Exposing => "'exposing'",
            Self::As => "'as'",
            Self::Where => "'where'",
            Self::Type => "'type'",
            Self::Alias => "'alias'",
            Self::Underscore => "'_'",
            Self::LBracket => "'['",
            Self::RBracket => "']'",
            Self::LBrace => "'{'",
            Self::RBrace => "'}'",
            Self::LParen => "'('",
            Self::RParen => "')'",
            Self::Comma => "','",
            Self::DoubleDot => "'..'",
            Self::Arrow => "'->'",
            Self::Equals => "'='",
            Self::Dot => "'.'",
            Self::Backslash => "'\\'",
            Self::Colon => "':'",
            Self::Pipe => "'|'",
            Self::Plus => "'+'",
            Self::Minus => "'-'",
            Self::Star => "'*'",
            Self::Slash => "'/'",
            Self::DoubleSlash => "'//'",
            Self::Caret => "'^'",
            Self::LineComment => "line comment",
            Self::BlockComment => "block comment",
            Self::IntLit => "integer literal",
            Self::FloatLit => "floating-point literal",
            Self::CharLit => "character literal",
            Self::StrLit => "string literal",
            Self::Ident => "identifier",
            Self::Whitespace => "whitespace",
            Self::Error => "an unrecognized token",
            _ => unreachable!(),
        })
    }
}

fn block_comment(lex: &mut logos::Lexer<TokenKind>) -> Option<()> {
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
    use crate::Lexer;

    fn check(input: &str, kind: TokenKind) {
        let mut lexer = Lexer::new(input);
        let token = lexer.next().unwrap();

        assert_eq!(token.kind, kind);
        assert_eq!(token.text, input);
    }

    #[test]
    fn lex_line_comment() {
        check("-- a single-line comment", TokenKind::LineComment);
    }

    #[test]
    fn lex_block_comment() {
        check(
            r#"{- a multi-line comment
                  {- can be nested -}
               -}"#,
            TokenKind::BlockComment,
        );
    }

    #[test]
    fn lex_integer_literal() {
        check("0", TokenKind::IntLit);
        check("42", TokenKind::IntLit);
        check("9000", TokenKind::IntLit);
        check("12_000", TokenKind::IntLit);
        check("5e3", TokenKind::IntLit);
        check("235e+12", TokenKind::IntLit);
        check("0b10101010", TokenKind::IntLit);
        check("0b_0101_0101", TokenKind::IntLit);
        check("0o537", TokenKind::IntLit);
        check("0o_265_103", TokenKind::IntLit);
        check("0xFF", TokenKind::IntLit);
        check("0x00_0A", TokenKind::IntLit);
    }

    #[test]
    fn lex_floating_point_literal() {
        check("3.14", TokenKind::FloatLit);
        check("0.123_456", TokenKind::FloatLit);
        check("6.022e23", TokenKind::FloatLit);
        check("6.022e+23", TokenKind::FloatLit);
        check("1.602e-19", TokenKind::FloatLit);
    }

    #[test]
    fn lex_character_literal() {
        check(r#"'a'"#, TokenKind::CharLit);
        check(r#"'0'"#, TokenKind::CharLit);
        check(r#"'Z'"#, TokenKind::CharLit);
        check(r#"'"'"#, TokenKind::CharLit);
        check(r#"'Σ'"#, TokenKind::CharLit);
        check(r#"'🙈'"#, TokenKind::CharLit);
        check(r#"'\t'"#, TokenKind::CharLit);
        check(r#"'\"'"#, TokenKind::CharLit);
        check(r#"'\''"#, TokenKind::CharLit);
        check(r#"'\u{1F648}'"#, TokenKind::CharLit);
    }

    #[test]
    fn lex_string_literal() {
        check(r#""Hello!""#, TokenKind::StrLit);
        check(r#""How are you?""#, TokenKind::StrLit);
        check(r#""🙈🙉🙊""#, TokenKind::StrLit);
        check(r#""this\n\t\"that\"""#, TokenKind::StrLit);
        check(r#""\u{1F648}\u{1F649}\u{1F64A}""#, TokenKind::StrLit);
        check(
            r#""""Triple double quotes let you
               create "multiline strings" which
               can have unescaped quotes and newlines.
               """"#,
            TokenKind::StrLit,
        );
    }

    #[test]
    fn lex_identifier() {
        check("a", TokenKind::Ident);
        check("identifier", TokenKind::Ident);
    }

    #[test]
    fn lex_whitespace() {
        check("   ", TokenKind::Whitespace);
        check("  \n ", TokenKind::Whitespace);
    }
}
