use crate::error::*;

/// Represents an invalid token.
pub type TokenError<'a> = (TokenType, ErrorType<'a>);

/// Represents a token scanned by the lexer.
#[derive(Debug, PartialEq)]
pub struct Token<'a> {
    pub text: &'a [u8],
    pub text_start: usize,
    pub type_: TokenType,
}

/// Represents the type of token scanned by the lexer.
#[derive(Debug, PartialEq)]
pub enum TokenType {
    /// # If
    ///
    /// Represents the _"if"_ keyword.
    ///
    /// Used in **if**-expressions.
    If,

    /// # Then
    ///
    /// Represents the _"then"_ keyword.
    ///
    /// Used in **if**-expressions.
    Then,

    /// # Else
    ///
    /// Represents the _"else"_ keyword.
    ///
    /// Used in **if**-expressions.
    Else,

    /// # Case
    ///
    /// Represents the _"case"_ keyword.
    ///
    /// Used in **case**-expressions.
    Case,

    /// # Of
    ///
    /// Represents the _"of"_ keyword.
    ///
    /// Used in **case**-expressions.
    Of,

    /// # Let
    ///
    /// Represents the _"let"_ keyword.
    ///
    /// Used in **let**-expressions.
    Let,

    /// # In
    ///
    /// Represents the _"in"_ keyword.
    ///
    /// Used in **let**-expressions.
    In,

    /// # Infix
    ///
    /// Represents the _"infix"_ keyword.
    ///
    /// Used in **infix**-expressions.
    Infix,

    /// # Left
    ///
    /// Represents the _"left"_ keyword.
    ///
    /// Used in **infix**-expressions.
    Left,

    /// # Right
    ///
    /// Represents the _"right"_ keyword.
    ///
    /// Used in **infix**-expressions.
    Right,

    /// # Non
    ///
    /// Represents the _"non"_ keyword.
    ///
    /// Used in **infix**-expressions.
    Non,

    /// # Module
    ///
    /// Represents the _"module"_ keyword.
    ///
    /// Used in **module**-expressions.
    Module,

    /// # Import
    ///
    /// Represents the _"import"_ keyword.
    ///
    /// Used in **import**-expressions.
    Import,

    /// # Exposing
    ///
    /// Represents the _"exposing"_ keyword.
    ///
    /// Used in **import**-expressions.
    Exposing,

    /// # As
    ///
    /// Represents the _"as"_ keyword.
    ///
    /// Used in **import**-expressions.
    As,

    /// # Where
    ///
    /// Represents the _"where"_ keyword.
    ///
    /// Used in **where**-expressions.
    Where,

    /// # Type
    ///
    /// Represents the _"type"_ keyword.
    ///
    /// Used in **type** declarations.
    Type,

    /// # Alias
    ///
    /// Represents the _"alias"_ keyword.
    ///
    /// Used in **type alias** declarations.
    Alias,

    /// # Backtick
    ///
    /// Represents the backtick _'`'_.
    ///
    /// Used as a delimiter to infix a function call.
    ///
    /// **Cannot** be used in a custom operator.
    Backtick,

    /// # Colon
    ///
    /// Represents the colon _':'_.
    ///
    /// Used to explicitly define the type of an expression.
    ///
    /// **Can** be used in a custom operator.
    Colon,

    /// # Comma
    ///
    /// Represents the comma _','_.
    ///
    /// Used to separate arguments in a list.
    ///
    /// **Cannot** be used in a custom operator.
    Comma,

    /// # Dot | Period
    ///
    /// Represents the period '.'.
    ///
    /// Used to access fields in a record.
    ///
    /// **Cannot** be used in a custom operator.
    Dot,

    /// # Left Brace | Opening Brace
    ///
    /// Represents the opening brace '{'.
    ///
    /// Used as a delimiter for record literals.
    ///
    /// **Cannot** be used in a custom operator.
    LeftBrace,

    /// # Left Bracket | Opening Bracket
    ///
    /// Represents the opening bracket '['.
    ///
    /// Used as a delimiter for list literals.
    ///
    /// **Cannot** be used in a custom operator.
    LeftBracket,

    /// # Left Parenthesis | Opening Parenthesis
    ///
    /// Represents the opening parenthesis '('.
    ///
    /// Used to override or disambiguate the order of operations.
    ///
    /// **Cannot** be used in a custom operator.
    LeftParen,

    /// # Right Brace | Closing Brace
    ///
    /// Represents the closing brace '}'.
    ///
    /// Used as a delimiter for record literals.
    ///
    /// **Cannot** be used in a custom operator.
    RightBrace,

    /// # Right Bracket | Closing Bracket
    ///
    /// Represents the closing bracket ']'.
    ///
    /// Used as a delimiter for list literals.
    ///
    /// **Cannot** be used in a custom operator.
    RightBracket,

    /// # Right Parenthesis | Closing Parenthesis
    ///
    /// Represents the closing parenthesis ')'.
    ///
    /// Used to override or disambiguate the order of operations.
    ///
    /// **Cannot** be used in a custom operator.
    RightParen,

    /// # Semicolon
    ///
    /// Represents the semicolon ';'.
    ///
    /// Used to separate two expressions within a monad.
    ///
    /// **Cannot** be used in a custom operator.
    Semicolon,

    /// # Equals | Equality Sign
    ///
    /// Represents the equality sign '='.
    ///
    /// Used for assignment.
    ///
    /// **Can** be used in a custom operator.
    Equals,

    /// # Arrow
    ///
    /// Represents the arrow "->".
    ///
    /// Used to separate function arguments.
    Arrow,

    /// # Double Dot
    ///
    /// Represents the double dot "..".
    ///
    /// Used to expose everything within a module.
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

    /// # Lowercase Identifier
    ///
    /// Represents a lowercase identifier.
    ///
    /// Example:
    /// firstName
    LowerIdent,

    /// # Uppercase Identifier
    ///
    /// Represents an uppercase identifier.
    ///
    /// Example:
    /// Int
    UpperIdent,

    /// # Custom Operator
    ///
    /// Represents a custom operator.
    ///
    /// Example:
    /// ++
    Operator,

    /// # Whitespace
    ///
    /// Represents a sequence of whitespace bytes.
    Whitespace,

    /// # Error
    ///
    /// Represents an invalid or unexpected byte.
    Error,
}
