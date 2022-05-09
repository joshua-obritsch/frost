#[derive(Debug, PartialEq)]
pub enum TokenType {
    If,
    Then,
    Else,
    Case,
    Of,
    Let,
    In,
    Infix,
    Left,
    Right,
    Non,
    Module,
    Import,
    Exposing,
    As,
    Where,
    Type,
    Alias,
    /// # Backtick
    ///
    /// Represents the backtick '`'.
    ///
    /// **Cannot** be used in a custom operator.
    Backtick,

    /// # Colon
    ///
    /// Represents the colon ':'.
    ///
    /// **Cannot** be used in a custom operator.
    Colon,

    /// # Comma
    ///
    /// Represents the comma ','.
    ///
    /// **Cannot** be used in a custom operator.
    Comma,

    /// # Dot | Period
    ///
    /// Represents the period '.'.
    ///
    /// **Cannot** be used in a custom operator.
    Dot,

    /// # Left Brace | Opening Curly Bracket
    ///
    /// Represents the opening curly bracket '{'.
    ///
    /// **Cannot** be used in a custom operator.
    LeftBrace,

    /// # Left Bracket | Opening Square Bracket
    ///
    /// Represents the opening square bracket '['.
    ///
    /// **Cannot** be used in a custom operator.
    LeftBracket,

    /// # Left Parenthesis | Opening Parenthesis
    ///
    /// Represents the opening parenthesis '('.
    ///
    /// **Cannot** be used in a custom operator.
    LeftParen,

    /// # Right Brace | Closing Curly Bracket
    ///
    /// Represents the closing curly bracket '}'.
    ///
    /// **Cannot** be used in a custom operator.
    RightBrace,

    /// # Right Bracket | Closing Square Bracket
    ///
    /// Represents the closing square bracket ']'.
    ///
    /// **Cannot** be used in a custom operator.
    RightBracket,

    /// # Right Parenthesis | Closing Parenthesis
    ///
    /// Represents the closing parenthesis ')'.
    ///
    /// **Cannot** be used in a custom operator.
    RightParen,

    /// # Semicolon
    ///
    /// Represents the semicolon ';'.
    ///
    /// **Cannot** be used in a custom operator.
    Semicolon,

    /// # Equals | Equality Sign
    ///
    /// Represents the equality sign '='.
    ///
    /// **Can** be used in a custom operator.
    Equals,

    /// # Arrow
    ///
    /// Represents the arrow "->".
    Arrow,

    /// # Double Dot
    ///
    /// Represents the double dot "..".
    DoubleDot,

    /// # Character Literal
    ///
    /// Represents a character literal.
    ///
    /// Example:
    /// 'f'
    CharLit,

    /// # Integer Literal
    ///
    /// Represents an integer literal.
    ///
    /// Example:
    /// 1234
    IntLit,

    /// # Floating-Point Literal
    ///
    /// Represents a floating-point literal.
    ///
    /// Example:
    /// 3.14
    FloatLit,

    /// # Binary Literal
    ///
    /// Represents a binary literal.
    ///
    /// Example:
    /// 0b10101010
    BinLit,

    /// # Octal Literal
    ///
    /// Represents an octal literal.
    ///
    /// Example:
    /// 0o537
    OctLit,

    /// # Hexadecimal Literal
    ///
    /// Represents a hexadecimal literal.
    ///
    /// Example:
    /// 0xFF
    HexLit,

    /// # String Literal | Single-Line String Literal
    ///
    /// Represents a single-line string literal.
    ///
    /// Example:
    /// "Hello, World!"
    StrLit,

    /// # Text Literal | Multiline String Literal
    ///
    /// Represents a multiline string literal.
    ///
    /// Example:
    /// """This is a multiline string which can span multiple lines and can
    /// have unescaped quotes and newlines.
    /// """
    TextLit,

    /// # Line Comment | Single-Line Comment
    ///
    /// Represents a comment that spans a single line.
    ///
    /// Example:
    /// -- This is a line comment.
    LineComment,

    /// # Block Comment | Multiline Comment
    ///
    /// Represents a comment that spans multiple lines.
    ///
    /// Example:
    /// {- This is a block comment
    ///    {- which can be nested -}
    ///    {- multiple times. -}
    /// -}
    BlockComment,

    /// # Identifier
    ///
    /// Represents an identifier.
    ///
    /// Example:
    /// firstName
    Identifier,

    /// # Custom Operator
    ///
    /// Represents a custom operator.
    ///
    /// Example:
    /// ++
    Operator,

    /// # Whitespace
    ///
    /// Represents a sequence of whitespace characters.
    Whitespace,

    /// # Error
    ///
    /// Represents an invalid or unexpected character.
    Error,
}
