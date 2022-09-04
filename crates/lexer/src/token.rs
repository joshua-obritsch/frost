/// A `Token` is a structure consisting of a `value` (an indivisible group of
/// characters) and a `type_` (a lexically unambiguous variant).
#[derive(Debug, PartialEq)]
pub struct Token<'a> {
    /// The number of the line in which the token is found.
    pub line_number: usize,

    /// The offset of the token relative to the start of the line.
    pub line_offset: usize,

    /// The offset of the start of the line relative to the start of the stream.
    pub line_start: usize,

    /// The type of token.
    pub type_: TokenType,

    /// The textual value of the token.
    pub value: &'a [u8],
}

/// A `TokenType` is a data type consisting of a fixed set of lexically unambiguous
/// variants.
#[derive(Debug, PartialEq)]
pub enum TokenType {
    /** ||> Reserved Keywords *******************************************************/

    /**  |> Module Declarations *****************************************************/

    /// # Module Keyword
    ///
    /// Used to introduce a module declaration.
    ///
    /// Defined by the following variant:
    ///
    /// - "module" | [109, 111, 100, 117, 108, 101]
    ModuleKeyword,

    /// # Exposing Keyword
    ///
    /// Used to expose a subset of functions and data types from a module in a module
    /// or import declaration.
    ///
    /// Defined by the following variant:
    ///
    /// - "exposing" | [101, 120, 112, 111, 115, 105, 110, 103]
    ExposingKeyword,

    /// # Where Keyword
    ///
    /// Used to introduce the body of a module declaration.
    ///
    /// Defined by the following variant:
    ///
    /// - "where" | [119, 104, 101, 114, 101]
    WhereKeyword,

    /**  |> Import Declarations *****************************************************/

    /// # Import Keyword
    ///
    /// Used to introduce an import declaration.
    ///
    /// Defined by the following variant:
    ///
    /// - "import" | [105, 109, 112, 111, 114, 116]
    ImportKeyword,

    /// # As Keyword
    ///
    /// Used to alias a module in an import declaration.
    ///
    /// Defined by the following variant:
    ///
    /// - "as" | [97, 115]
    AsKeyword,

    /**  |> Type Declarations *******************************************************/

    /// # Type Keyword
    ///
    /// Used to declare a custom data type.
    /// Used together with the keyword `alias` to declare a type alias.
    ///
    /// Defined by the following variant:
    ///
    /// - "type" | [116, 121, 112, 101]
    TypeKeyword,

    /// # Alias Keyword
    ///
    /// Used together with the keyword `type` to declare a type alias.
    ///
    /// Defined by the following variant:
    ///
    /// - "alias" | [97, 108, 105, 97, 115]
    AliasKeyword,

    /**  |> If-Expressions **********************************************************/

    /// # If Keyword
    ///
    /// Used to introduce an if-expression.
    ///
    /// Defined by the following variant:
    ///
    /// - "if" | [105, 102]
    IfKeyword,

    /// # Then Keyword
    ///
    /// Used to introduce the true branch of an if-expression.
    ///
    /// Defined by the following variant:
    ///
    /// - "then" | [116, 104, 101, 110]
    ThenKeyword,

    /// # Else Keyword
    ///
    /// Used to introduce the false branch of an if-expression.
    ///
    /// Defined by the following variant:
    ///
    /// - "else" | [101, 108, 115, 101]
    ElseKeyword,

    /**  |> Case-Expressions ********************************************************/

    /// # Case Keyword
    ///
    /// Used to introduce a case-expression.
    ///
    /// Defined by the following variant:
    ///
    /// - "case" | [99, 97, 115, 101]
    CaseKeyword,

    /// # Of Keyword
    ///
    /// Used to introduce the body of a case-expression.
    ///
    /// Defined by the following variant:
    ///
    /// - "of" | [111, 102]
    OfKeyword,

    /**  |> Let-Expressions *********************************************************/

    /// # Let Keyword
    ///
    /// Used to introduce a let-expression.
    ///
    /// Defined by the following variant:
    ///
    /// - "let" | [108, 101, 116]
    LetKeyword,

    /// # In Keyword
    ///
    /// Used to introduce the body of a let-expression.
    ///
    /// Defined by the following variant:
    ///
    /// - "in" | [105, 110]
    InKeyword,

    /**  |> Operator Declarations ***************************************************/

    /// # Infix Keyword
    ///
    /// Used to introduce an operator declaration.
    ///
    /// Defined by the following variant:
    ///
    /// - "infix" | [105, 110, 102, 105, 120]
    InfixKeyword,

    /// # Left Keyword
    ///
    /// Used to declare an operator as left-associative in an operator declaration.
    ///
    /// Defined by the following variant:
    ///
    /// - "left" | [108, 101, 102, 116]
    LeftKeyword,

    /// # Right Keyword
    ///
    /// Used to declare an operator as right-associative in an operator declaration.
    ///
    /// Defined by the following variant:
    ///
    /// - "right" | [114, 105, 103, 104, 116]
    RightKeyword,

    /// # Non Keyword
    ///
    /// Used to declare an operator as non-associative in an operator declaration.
    ///
    /// Defined by the following variant:
    ///
    /// - "non" | [110, 111, 110]
    NonKeyword,

    /** ||> Reserved Symbols ********************************************************/

    /// # Backslash
    ///
    /// Used to introduce a lambda function.
    ///
    /// Defined by the following variant:
    ///
    /// - '\\' | 92
    Backslash,

    /// # Colon
    ///
    /// Used to declare a data type.
    ///
    /// Defined by the following variant:
    ///
    /// - ':' | 58
    Colon,

    /// # Comma
    ///
    /// Used to separate elements within a list.
    ///
    /// Defined by the following variant:
    ///
    /// - ',' | 44
    Comma,

    /// # Equals Sign
    ///
    /// Used to assign a value to a variable or record field.
    ///
    /// Defined by the following variant:
    ///
    /// - '=' | 61
    EqualsSign,

    /// # Left Brace
    ///
    /// Used to introduce a record literal.
    ///
    /// Defined by the following variant:
    ///
    /// - '{' | 123
    LeftBrace,

    /// # Left Bracket
    ///
    /// Used to introduce a list literal.
    ///
    /// Defined by the following variant:
    ///
    /// - '[' | 91
    LeftBracket,

    /// # Left Parenthesis
    ///
    /// Used together with the right parenthesis `)` to override the order of operations
    /// in an expression.
    /// Used together with the right parenthesis `)` and the keyword `exposing` to
    /// delimit exposed functions and data types in an import or module declaration.
    ///
    /// Defined by the following variant:
    ///
    /// - '(' | 40
    LeftParenthesis,

    /// # Period
    ///
    /// Used to access a record field.
    ///
    /// Defined by the following variant:
    ///
    /// - '.' | 46
    Period,

    /// # Right Brace
    ///
    /// Used to terminate a record literal.
    ///
    /// Defined by the following variant:
    ///
    /// - '}' | 125
    RightBrace,

    /// # Right Bracket
    ///
    /// Used to terminate a list literal.
    ///
    /// Defined by the following variant:
    ///
    /// - ']' | 93
    RightBracket,

    /// # Right Parenthesis
    ///
    /// Used together with the left parenthesis `(` to override the order of operations
    /// in an expression.
    /// Used together with the left parenthesis `(` and the keyword `exposing` to delimit
    /// exposed functions and data types in an import or module declaration.
    ///
    /// Defined by the following variant:
    ///
    /// - ')' | 41
    RightParenthesis,

    /// # Underscore
    ///
    /// Used as a placeholder to ignore a variable.
    /// Used as the default case in a case-expression.
    ///
    /// Defined by the following variant:
    ///
    /// - '_' | 95
    Underscore,

    /// # Vertical Bar
    ///
    /// Used to introduce a record update.
    ///
    /// Defined by the following variant:
    ///
    /// - '|' | 124
    VerticalBar,

    /** ||> Reserved Operators ******************************************************/

    /// # Ellipsis
    ///
    /// Used to expose all functions and data types in import and module declarations.
    ///
    /// Defined by the following variant:
    ///
    /// - ".." | [46, 46]
    Ellipsis,

    /// # Function Arrow
    ///
    /// Used to separate the argument and return type of a function.
    /// Used to introduce a branch within a case-expression.
    ///
    /// Defined by the following variant:
    ///
    /// - "->" | [45, 62]
    FunctionArrow,

    /** Custom Operators ************************************************************/

    /// # Custom Operator
    ///
    /// Defined by the following regular expression:
    ///
    /// - [+-/*=.<>:&|^?%!]{2,}|[+\-/*<>&^?%!]{1}
    CustomOperator,

    /** ||> Literals ****************************************************************/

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

    /** Comments ********************************************************************/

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

    /** Identifiers *****************************************************************/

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

    /** Whitespace ******************************************************************/

    /// # Indentation
    ///
    /// Defined by the following regular expression:
    ///
    /// - [\x09-\x0D\x20]*
    Indentation,

    /// # Newline
    ///
    /// Defined by the following regular expression:
    ///
    /// - [\x0A]
    Newline,
}
