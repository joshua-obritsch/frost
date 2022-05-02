#[derive(Debug, PartialEq)]
pub enum TokenType {
    /// # Backslash
    ///
    /// Represents the backslash "\\".
    Backslash,

    /// # Backtick
    ///
    /// Represents the backtick "`".
    Backtick,

    /// # Colon
    ///
    /// Represents the colon ":".
    Colon,

    /// # Comma
    ///
    /// Represents the comma ",".
    Comma,

    /// # Dot | Period
    ///
    /// Represents the period ".".
    Dot,

    /// # Equals | Equality Symbol
    ///
    /// Represents the equality symbol "=".
    Equals,

    /// # Left Brace | Opening Curly Bracket
    ///
    /// Represents the opening curly bracket "{".
    LeftBrace,

    /// # Left Bracket | Opening Square Bracket
    ///
    /// Represents the opening square bracket "[".
    LeftBracket,

    /// # Left Parenthesis | Opening Parenthesis
    ///
    /// Represents the opening parenthesis "(".
    LeftParen,

    /// # Vertical Pipe
    ///
    /// Represents the vertical pipe "|".
    Pipe,

    /// # Right Brace | Closing Curly Bracket
    ///
    /// Represents the closing curly bracket "}".
    RightBrace,

    /// # Right Bracket | Closing Square Bracket
    ///
    /// Represents the closing square bracket "]".
    RightBracket,

    /// # Right Parenthesis | Closing Parenthesis
    ///
    /// Represents the closing parenthesis ")".
    RightParen,

    /// # Semicolon
    ///
    /// Represents the semicolon ";".
    Semicolon,

    /// # Underscore
    ///
    /// Represents the underscore "_".
    Underscore,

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

    /// # String Literal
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
    /// """This is a multiline string which
    /// can have unescaped quotes and newlines.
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
    Ident,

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
    White,

    /// # Error
    ///
    /// Represents an invalid or unexpected character.
    Error,
}
