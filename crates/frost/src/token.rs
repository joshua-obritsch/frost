#[derive(Debug, PartialEq)]
pub enum TokenType {
    // Single-Character Symbols
    Backslash,
    Backtick,
    Colon,
    Comma,
    Dot,
    Equals,
    LeftBrace,
    LeftBracket,
    LeftParen,
    RightBrace,
    RightBracket,
    RightParen,
    Semicolon,
    Underscore,
    VerticalPipe,

    // Double-Character Symbols
    Arrow,
    DoubleDot,

    // Custom Operator
    Operator,

    // Whitespace
    Whitespace,

    // Identifiers
    Identifier,

    // Literals
    CharLiteral,
    FloatLiteral,
    IntLiteral,
    StringLiteral,

    // Comments
    BlockComment,
    LineComment,

    // Invalid or Unexpected Character
    Error,
}
