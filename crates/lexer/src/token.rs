// all symbols
// !"#$%&'()*+,-./:;<=>?@[\]^_`{|}~
// binop
// +-/*=.<>:&|^?%!
// unused
// #$;@`~
// special
// "',\_
// parens
// ()[]{}
// reserved
// . | -> = : ..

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
    /** Reserved Keywords *********************************************************/

    /// # Type Keyword
    ///
    /// Defined by the following variant:
    ///
    /// - "type" | [116, 121, 112, 101]
    TypeKeyword,

    /// # Alias Keyword
    ///
    /// Defined by the following variant:
    ///
    /// - "alias" | [97, 108, 105, 97, 115]
    AliasKeyword,

    /// # If Keyword
    ///
    /// Defined by the following variant:
    ///
    /// - "if" | [105, 102]
    IfKeyword,

    /// # Then Keyword
    ///
    /// Defined by the following variant:
    ///
    /// - "then" | [116, 104, 101, 110]
    ThenKeyword,

    /// # Else Keyword
    ///
    /// Defined by the following variant:
    ///
    /// - "else" | [101, 108, 115, 101]
    ElseKeyword,

    /// # Case Keyword
    ///
    /// Defined by the following variant:
    ///
    /// - "case" | [99, 97, 115, 101]
    CaseKeyword,

    /// # Of Keyword
    ///
    /// Defined by the following variant:
    ///
    /// - "of" | [111, 102]
    OfKeyword,

    /// # Let Keyword
    ///
    /// Defined by the following variant:
    ///
    /// - "let" | [108, 101, 116]
    LetKeyword,

    /// # In Keyword
    ///
    /// Defined by the following variant:
    ///
    /// - "in" | [105, 110]
    InKeyword,

    /// # Infix Keyword
    ///
    /// Defined by the following variant:
    ///
    /// - "infix" | [105, 110, 102, 105, 120]
    InfixKeyword,

    /// # Left Keyword
    ///
    /// Defined by the following variant:
    ///
    /// - "left" | [108, 101, 102, 116]
    LeftKeyword,

    /// # Right Keyword
    ///
    /// Defined by the following variant:
    ///
    /// - "right" | [114, 105, 103, 104, 116]
    RightKeyword,

    /// # Non Keyword
    ///
    /// Defined by the following variant:
    ///
    /// - "non" | [110, 111, 110]
    NonKeyword,

    /// # Module Keyword
    ///
    /// Defined by the following variant:
    ///
    /// - "module" | [109, 111, 100, 117, 108, 101]
    ModuleKeyword,

    /// # Import Keyword
    ///
    /// Defined by the following variant:
    ///
    /// - "import" | [105, 109, 112, 111, 114, 116]
    ImportKeyword,

    /// # Exposing Keyword
    ///
    /// Defined by the following variant:
    ///
    /// - "exposing" | [101, 120, 112, 111, 115, 105, 110, 103]
    ExposingKeyword,

    /// # As Keyword
    ///
    /// Defined by the following variant:
    ///
    /// - "as" | [97, 115]
    AsKeyword,

    /// # Where Keyword
    ///
    /// Defined by the following variant:
    ///
    /// - "where" | [119, 104, 101, 114, 101]
    WhereKeyword,

    /** Reserved Symbols **********************************************************/

    /// # Backslash
    ///
    /// Defined by the following variant:
    ///
    /// - '\\' | 92
    Backslash,

    /// # Colon
    ///
    /// Defined by the following variant:
    ///
    /// - ':' | 58
    Colon,

    /// # Comma
    ///
    /// Defined by the following variant:
    ///
    /// - ',' | 44
    Comma,

    /// # Equals Sign
    ///
    /// Defined by the following variant:
    ///
    /// - '=' | 61
    EqualsSign,

    /// # Left Brace
    ///
    /// Defined by the following variant:
    ///
    /// - '{' | 123
    LeftBrace,

    /// # Left Bracket
    ///
    /// Defined by the following variant:
    ///
    /// - '[' | 91
    LeftBracket,

    /// # Left Parenthesis
    ///
    /// Defined by the following variant:
    ///
    /// - '(' | 40
    LeftParenthesis,

    /// # Period
    ///
    /// Defined by the following variant:
    ///
    /// - '.' | 46
    Period,

    /// # Right Brace
    ///
    /// Defined by the following variant:
    ///
    /// - '}' | 125
    RightBrace,

    /// # Right Bracket
    ///
    /// Defined by the following variant:
    ///
    /// - ']' | 93
    RightBracket,

    /// # Right Parenthesis
    ///
    /// Defined by the following variant:
    ///
    /// - ')' | 41
    RightParenthesis,

    /// # Underscore
    ///
    /// Defined by the following variant:
    ///
    /// - '_' | 95
    Underscore,

    /// # Vertical Bar
    ///
    /// Defined by the following variant:
    ///
    /// - '|' | 124
    VerticalBar,

    /** Reserved Operators ********************************************************/

    /// # Ellipsis
    ///
    /// Defined by the following variant:
    ///
    /// - ".." | [46, 46]
    Ellipsis,

    /// # Function Arrow
    ///
    /// Defined by the following variant:
    ///
    /// - "->" | [45, 62]
    FunctionArrow,

    /** Literals ******************************************************************/

    /// # Character Literal
    ///
    /// Defined by the following regular expression:
    ///
    /// - '(\\u{[0-9A-Fa-f]+}|\\[\x20-\x7E]{1}|[^\x00-\x1F]{1})'
    CharacterLiteral,

    /// # Integer Literal
    ///
    /// Defined by the following regular expression:
    ///
    /// - [0-9][0-9_]*([Ee]\+?[0-9]+)?
    IntegerLiteral,

    /// # Floating-Point Literal
    ///
    /// Defined by the following regular expression:
    ///
    /// - [0-9][0-9_]*\.[0-9][0-9_]*([Ee][+\-]?[0-9]+)?
    FloatingPointLiteral,

    /// # Binary Literal
    ///
    /// Defined by the following regular expression:
    ///
    /// - 0[Bb][01][01_]*
    BinaryLiteral,

    /// # Octal Literal
    ///
    /// Defined by the following regular expression:
    ///
    /// - 0[Oo][0-7][0-7_]*
    OctalLiteral,

    /// # Hexadecimal Literal
    ///
    /// Defined by the following regular expression:
    ///
    /// - 0[Xx][0-9A-Fa-f][0-9A-Fa-f_]*
    HexadecimalLiteral,

    /// # Singleline String Literal
    ///
    /// Defined by the following regular expression:
    ///
    /// - "(\\[\x20-\x7E]|[^"\\\x00-\x1F])*"
    SinglelineStringLiteral,

    /// # Multiline String Literal
    ///
    /// Defined by the following regular expression:
    ///
    /// - """[^\x00-\x08\x0E-\x1F]*"""
    MultilineStringLiteral,

    /** Comments ******************************************************************/

    /// # Singleline Comment
    ///
    /// Defined by the following regular expression:
    ///
    /// - --[^\n\r]*
    SinglelineComment,

    /// # Multiline Comment
    ///
    /// Defined by a custom implementation that allows recursion.
    MultilineComment,

    /** Identifiers ***************************************************************/

    /// # Lowercase Identifier
    ///
    /// Defined by the following regular expression:
    ///
    /// - [a-z][0-9A-Za-z_]*
    LowercaseIdentifier,

    /// # Uppercase Identifier
    ///
    /// Defined by the following regular expression:
    ///
    /// - [A-Z][0-9A-Za-z_]*
    UppercaseIdentifier,

    /** Miscellaneous *************************************************************/

    /// # Custom Operator
    ///
    /// Defined by the following regular expression:
    ///
    /// - [+-/*=.<>:&|^?%!]{2,}|[+\-/*<>&^?%!]{1}
    CustomOperator,

    /// # Whitespace
    ///
    /// Defined by the following regular expression:
    ///
    /// - [\x09-\x0D\x20]*
    Whitespace,
}
