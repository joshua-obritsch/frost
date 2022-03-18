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
    IfKw,
    #[token("then")]
    ThenKw,
    #[token("else")]
    ElseKw,

    // Case Expression
    #[token("case")]
    CaseKw,
    #[token("of")]
    OfKw,

    // Let Expression
    #[token("let")]
    LetKw,
    #[token("in")]
    InKw,

    // Infix Operator Declaration
    #[token("infix")]
    InfixKw,
    #[token("left")]
    LeftKw,
    #[token("right")]
    RightKw,
    #[token("non")]
    NonKw,

    // Module Declaration
    #[token("module")]
    ModuleKw,
    #[token("import")]
    ImportKw,
    #[token("exposing")]
    ExposingKw,
    #[token("as")]
    AsKw,
    #[token("where")]
    WhereKw,

    // Type Declaration
    #[token("type")]
    TypeKw,
    #[token("alias")]
    AliasKw,

    // ------------------------------------------------------------------------
    // Operators

    // Type Specification Operator
    #[token(":")]
    TypeOp,

    // ------------------------------------------------------------------------
    // Mathematical Operators

    // Addition Operator
    #[token("+")]
    AddOp,
    // Subtraction Operator
    #[token("-")]
    SubOp,
    // Multiplication Operator
    #[token("*")]
    MulOp,
    // Floating-point Division Operator
    #[token("/")]
    FDivOp,
    // Integer Division Operator
    #[token("//")]
    IDivOp,
    // Exponentiation Operator
    #[token("^")]
    PowOp,

    // ------------------------------------------------------------------------
    // Literals

    // Character Literal
    #[regex("'[^']'")]
    CharLit,
    // Floating-point Literal
    #[regex("[+-]?[0-9]+.[0-9]+", priority = 1)]
    FloatLit,
    // Integer Literal
    #[regex("[+-]?[0-9]+", priority = 2)]
    IntLit,
    // String Literal
    #[regex(r#""(\\"|[^"])*""#)]
    StrLit,

    // ------------------------------------------------------------------------
    // Miscellaneous

    // Identifier
    #[regex("[A-Za-z][A-Za-z0-9]+")]
    Ident,

    // Whitespace
    #[regex(" +")]
    Whitespace,

    // Error
    #[error]
    Error,

    // Root
    Root,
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
    type Item = (SyntaxKind, &'a str);

    fn next(&mut self) -> Option<Self::Item> {
        let kind = self.inner.next()?;
        let text = self.inner.slice();

        Some((kind, text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(input: &str, kind: SyntaxKind) {
        let mut lexer = Lexer::new(input);

        assert_eq!(lexer.next(), Some((kind, input)));
    }

    #[test]
    fn lex_numeric_literal() {
        check("123", SyntaxKind::IntLit);
    }

    #[test]
    fn lex_floating_point_literal() {
        check("123.456", SyntaxKind::FloatLit);
    }

    #[test]
    fn lex_character_literal() {
        check("'a'", SyntaxKind::CharLit);
    }

    #[test]
    fn lex_string_literal() {
        check("\"abc\"", SyntaxKind::StrLit);
    }

    #[test]
    fn lex_string_literal_with_escaped_double_quotes() {
        check("\"a\\\"bc\"", SyntaxKind::StrLit);
    }

    #[test]
    fn lex_identifier() {
        check("identifier", SyntaxKind::Ident);
    }

    #[test]
    fn lex_spaces() {
        check("   ", SyntaxKind::Whitespace);
    }
}
