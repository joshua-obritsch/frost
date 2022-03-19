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

    // Catchall
    #[token("_")]
    CatchallKw,

    // ------------------------------------------------------------------------
    // Delimiters and Separators

    // Open Bracket Delimiter
    #[token("[")]
    OpenBracketDel,

    // Closed Bracket Delimiter
    #[token("]")]
    ClosedBracketDel,

    // Open Curly Bracket Delimiter
    #[token("{")]
    OpenBraceDel,

    // Closed Curly Bracket Delimiter
    #[token("}")]
    ClosedBraceDel,

    // Open Parenthesis Delimiter
    #[token("(")]
    OpenParenDel,

    // Closed Parenthesis Delimiter
    #[token(")")]
    ClosedParenDel,

    // Comma Separator
    #[token(",")]
    CommaSep,

    // ------------------------------------------------------------------------
    // Operators

    // Expose All Operator
    #[token("..")]
    AllOp,

    // Arrow Operator
    #[token("->")]
    ArrowOp,

    // Assignment Operator
    #[token("=")]
    AssignmentOp,

    // Record Field Operator
    #[token(".")]
    FieldOp,

    // Lambda Operator
    #[token("\\")]
    LambdaOp,

    // Type Specification Operator
    #[token(":")]
    TypeOp,

    // Record Update Operator
    #[token("|")]
    UpdateOp,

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
    // Comments

    // Single-line Comment
    #[regex(r#"\-\-[^\n]*"#)]
    LineComment,

    // Multi-line comment
    #[regex(r"\{\-([^-]|\-*[^-}])*\-+\}")]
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
    #[regex(r"\{\-([^-]|\-+[^-}])*\-?")]
    #[error]
    Error,

    // Root
    Root,

    // Binary Expr
    BinaryExpr,

    // Prefix Expr
    PrefixExpr,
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
    fn lex_line_comment() {
        check("-- a single-line comment", SyntaxKind::LineComment);
    }

    #[test]
    fn lex_block_comment() {
        check(
            r#"{- a multi-line comment
                  cannot be nested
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
    fn lex_spaces() {
        check("   ", SyntaxKind::Whitespace);
    }
}
