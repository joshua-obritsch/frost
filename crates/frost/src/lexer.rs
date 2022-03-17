use logos::Logos;
use num_derive::{FromPrimitive, ToPrimitive};

#[derive(
    Clone, Copy, Debug, Eq, FromPrimitive, Hash, Logos, Ord, PartialEq, PartialOrd, ToPrimitive,
)]
pub(crate) enum SyntaxKind {
    // ------------------------------------------------------------------------
    // Keywords

    // If Expressions
    #[token("if")]
    IfKeyword,
    #[token("then")]
    ThenKeyword,
    #[token("else")]
    ElseKeyword,

    // Case Expressions
    #[token("case")]
    CaseKeyword,
    #[token("of")]
    OfKeyword,

    // Let Expressions
    #[token("let")]
    LetKeyword,
    #[token("in")]
    InKeyword,

    // Infix Operator Declaration
    #[token("infix")]
    InfixKeyword,
    #[token("left")]
    LeftKeyword,
    #[token("right")]
    RightKeyword,
    #[token("non")]
    NonKeyword,

    // Module Declaration
    #[token("module")]
    ModuleKeyword,
    #[token("import")]
    ImportKeyword,
    #[token("exposing")]
    ExposingKeyword,
    #[token("as")]
    AsKeyword,
    #[token("where")]
    WhereKeyword,

    // Type Declaration
    #[token("type")]
    TypeKeyword,
    #[token("alias")]
    AliasKeyword,

    // ------------------------------------------------------------------------
    // Operators

    // Type Specification Operator
    #[token(":")]
    TypeOperator,

    // ------------------------------------------------------------------------
    // Mathematical Operators

    // Addition Operator
    #[token("+")]
    AddOperator,
    // Subtraction Operator
    #[token("-")]
    SubOperator,
    // Multiplication Operator
    #[token("*")]
    MulOperator,
    // Floating-point Division Operator
    #[token("/")]
    FDivOperator,
    // Integer Division Operator
    #[token("//")]
    IDivOperator,
    // Exponentiation Operator
    #[token("^")]
    PowOperator,

    // ------------------------------------------------------------------------
    // Identifiers

    // Identifiers
    #[regex("[A-Za-z][A-Za-z0-9]+")]
    Identifier,

    // ------------------------------------------------------------------------
    // Literals

    // Numeric Literal
    #[regex("[+-]?[0-9]+", priority = 2)]
    NumericLiteral,
    // Floating-point Literal
    #[regex("[+-]?[0-9]+.[0-9]+", priority = 1)]
    FloatingPointLiteral,

    // Character Literal
    #[regex("'[^']'")]
    CharacterLiteral,

    // String Literal
    #[regex("\"[^\"]*\"")]
    StringLiteral,

    // ------------------------------------------------------------------------
    // Miscellaneous

    // Whitespace
    #[regex(" +")]
    Whitespace,

    // Errors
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
    fn lex_identifier() {
        check("identifier", SyntaxKind::Identifier);
    }

    #[test]
    fn lex_numeric_literal() {
        check("123", SyntaxKind::NumericLiteral);
    }

    #[test]
    fn lex_floating_point_literal() {
        check("123.456", SyntaxKind::FloatingPointLiteral);
    }

    #[test]
    fn lex_character_literal() {
        check("'a'", SyntaxKind::CharacterLiteral);
    }

    #[test]
    fn lex_string_literal() {
        check("\"abc\"", SyntaxKind::StringLiteral);
    }

    #[test]
    fn lex_spaces() {
        check("   ", SyntaxKind::Whitespace);
    }
}
