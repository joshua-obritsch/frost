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

    /// # Binary Literal
    ///
    /// Represents a binary literal.
    ///
    /// Format: `0[bB]_*[01][01_]*`
    ///
    /// Example:
    /// ```frost
    /// 0b10101010
    /// ```
    BinLit,
    Char,
    Float,
    Hexadecimal,
    Integer,
    MultiString,
    Octal,
    SingleString,

    /// # Block Comment | Multiline Comment
    ///
    /// Represents a comment that spans multiple lines.
    ///
    /// Format:
    ///
    /// Example:
    /// ```frost
    /// {- This is a block comment
    ///    {- which can be nested -}
    ///    {- multiple times. -}
    /// -}
    /// ```
    BlockComment,

    /// # Line Comment | Singleline Comment
    ///
    /// Represents a comment that spans a single line.
    ///
    /// Format: `\-\-[^\n]*`
    ///
    /// Example:
    /// ```frost
    /// -- This is a line comment.
    /// ```
    LineComment,

    /// # Error
    ///
    /// Represents an invalid or unexpected character.
    Error,
}
