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

    /// # Type Keyword _"type"_
    ///
    /// Used to define custom types and type aliases.
    TypeKeyword,

    /// # Alias Keyword _"alias"_
    ///
    /// Used to define type aliases.
    AliasKeyword,

    /// # If Keyword _"if"_
    ///
    /// Used in if-expressions.
    IfKeyword,

    /// # Then Keyword _"then"_
    ///
    /// Used in if-expressions.
    ThenKeyword,

    /// # Else Keyword _"else"_
    ///
    /// Used in if-expressions.
    ElseKeyword,

    /// # Case Keyword _"case"_
    ///
    /// Used in case-expressions.
    CaseKeyword,

    /// # Of Keyword _"of"_
    ///
    /// Used in case-expressions.
    OfKeyword,

    /// # Let Keyword _"let"_
    ///
    /// Used in let-expressions.
    LetKeyword,

    /// # In Keyword _"in"_
    ///
    /// Used in let-expressions.
    InKeyword,

    /// # Infix Keyword _"infix"_
    ///
    /// Used to define infix operators.
    InfixKeyword,

    /// # Left Keyword _"left"_
    ///
    /// Used to define an infix operator as left-associative.
    LeftKeyword,

    /// # Right Keyword _"right"_
    ///
    /// Used to define an infix operator as right-associative.
    RightKeyword,

    /// # Non Keyword _"non"_
    ///
    /// Used to define an infix operator as non-associative.
    NonKeyword,

    /// # Module Keyword _"module"_
    ///
    /// Used to define a module.
    ModuleKeyword,

    /// # Import Keyword _"import"_
    ///
    /// Used to import a module.
    ImportKeyword,

    /// # Exposing Keyword _"exposing"_
    ///
    /// Used to expose functions and data types from a module.
    ExposingKeyword,

    /// # As Keyword _"as"_
    ///
    /// Used to qualify an import with an alias.
    AsKeyword,

    /// # Where Keyword _"where"_
    ///
    /// Used in where-expressions.
    WhereKeyword,

    /** Reserved Symbols **********************************************************/

    /// # Backslash _'\\\\'_
    ///
    /// Used to signify a lambda function.
    ///
    /// **Cannot** be used _in_ or _as_ a custom operator.
    Backslash,

    /// # Colon _':'_
    ///
    /// Used to signify a type annotation.
    ///
    /// **Can** be used _in_ but not _as_ a custom operator.
    Colon,

    /// # Comma _','_
    ///
    /// Used to separate arguments in a list.
    ///
    /// **Cannot** be used _in_ or _as_ a custom operator.
    Comma,

    /// # Equals Sign _'='_
    ///
    /// Used to signify assignment.
    ///
    /// **Can** be used _in_ but not _as_ a custom operator.
    EqualsSign,

    /// # Left Brace _'{'_
    ///
    /// Used as the opening delimiter for record literals.
    ///
    /// **Cannot** be used _in_ or _as_ a custom operator.
    LeftBrace,

    /// # Left Bracket _'['_
    ///
    /// Used as the opening delimiter for list literals.
    ///
    /// **Cannot** be used _in_ or _as_ a custom operator.
    LeftBracket,

    /// # Left Parenthesis _'('_
    ///
    /// Used as the opening delimiter to override the order of operations.
    ///
    /// **Cannot** be used _in_ or _as_ a custom operator.
    LeftParenthesis,

    /// # Period _'.'_
    ///
    /// Used to access fields in a record.
    ///
    /// **Can** be used _in_ but not _as_ a custom operator.
    Period,

    /// # Right Brace _'}'_
    ///
    /// Used as the closing delimiter for record literals.
    ///
    /// **Cannot** be used _in_ or _as_ a custom operator.
    RightBrace,

    /// # Right Bracket _']'_
    ///
    /// Used as the closing delimiter for list literals.
    ///
    /// **Cannot** be used _in_ or _as_ a custom operator.
    RightBracket,

    /// # Right Parenthesis _')'_
    ///
    /// Used as the closing delimiter to override the order of operations.
    ///
    /// **Cannot** be used _in_ or _as_ a custom operator.
    RightParenthesis,

    /// # Underscore _'\_'_
    ///
    /// Used to signify that a variable should be ignored.
    ///
    /// **Cannot** be used _in_ or _as_ a custom operator.
    Underscore,

    /// # Vertical Bar _'|'_
    ///
    /// Used to signify a record update.
    ///
    /// **Can** be used _in_ but not _as_ a custom operator.
    VerticalBar,

    /** Reserved Operators ********************************************************/

    /// # Ellipsis _".."_
    ///
    /// Used to expose everything from a module.
    Ellipsis,

    /// # Function Arrow _"->"_
    ///
    /// Used to separate function arguments in type annotations.
    /// Used in lambda functions to separate the arguments from the body.
    /// Used to signify a branch in a case-expression.
    FunctionArrow,

    /** Literals ******************************************************************/

    /// # Character Literal _"Char"_
    ///
    /// A `Char` is a single unicode character. Valid syntax includes:
    ///
    /// - 'a'
    /// - '0'
    /// - 'Z'
    /// - '?'
    /// - '"'
    /// - 'Σ'
    /// - '🙈'
    /// - '\t'
    /// - '\"'
    /// - '\''
    /// - '\u{1F648}'
    CharacterLiteral,

    /// # Integer Literal _"Int"_
    ///
    /// An `Int` is a whole number. Valid syntax includes:
    ///
    /// - 0
    /// - 42
    /// - 6174
    /// - 186_282
    /// - 10e100
    /// - 235E+12
    IntegerLiteral,

    /// # Floating-Point Literal _"Float"_
    ///
    /// A `Float` is a floating-point number. Valid syntax includes:
    ///
    /// - 0
    /// - 42
    /// - 3.1415
    /// - 2.7182
    /// - 6.022e23
    /// - 6.022_151E+23
    /// - 1.602e-19
    /// - 6.626_068E-34
    FloatingPointLiteral,

    /// # Binary Literal _"Int"_
    ///
    /// A binary literal is an `Int`. Valid syntax includes:
    ///
    /// - 0b01000110
    /// - 0B01110010
    /// - 0b0110_1111
    /// - 0B_01110011
    /// - 0b_0111_0100
    BinaryLiteral,

    /// # Octal Literal _"Int"_
    ///
    /// An octal literal is an `Int`. Valid syntax includes:
    ///
    /// - 0o530
    /// - 0O644
    /// - 0o_755
    OctalLiteral,

    /// # Hexadecimal Literal _"Int"_
    ///
    /// A hexadecimal literal is an `Int`. Valid syntax includes:
    ///
    /// - 0xFF
    /// - 0X1234
    /// - 0x_57_3A
    HexadecimalLiteral,

    /// # Singleline String Literal _"String"_
    ///
    /// A singleline string literal is a `String`. Valid syntax includes:
    ///
    /// - "Hello!"
    /// - "How are you?"
    /// - "🙈🙉🙊"
    /// - "this\n\t\\"that\\""
    /// - "\u{1F648}\u{1F649}\u{1F64A}"
    SinglelineStringLiteral,

    /// # Multiline String Literal _"String"_
    ///
    /// A multiline string literal is a `String`. Valid syntax includes:
    ///
    /// - """Triple double quotes let you
    ///   create "multiline strings" which
    ///   can have unescaped quotes and newlines.
    ///   """
    MultilineStringLiteral,

    /** Comments ******************************************************************/

    /// # Singleline Comment
    ///
    /// A singleline comment spans a single line. Valid syntax includes:
    ///
    /// - -- This is a line comment.
    SinglelineComment,

    /// # Multiline Comment
    ///
    /// A multiline comment spans multiple lines. Valid syntax includes:
    ///
    /// - {- This is a block comment
    ///      {- which can be nested -}
    ///      {- multiple times. -}
    ///   -}
    MultilineComment,

    /** Identifiers ***************************************************************/

    /// # Lowercase Identifier
    ///
    /// A lowercase identifier is used to name functions. Valid syntax includes:
    ///
    /// - a
    /// - hello
    /// - myName
    /// - identifier
    /// - hi123
    LowercaseIdentifier,

    /// # Uppercase Identifier
    ///
    /// An uppercase identifier is used to name modules, data types, custom types
    /// and type aliases. Valid syntax includes:
    ///
    /// - A
    /// - Hello
    /// - MyName
    /// - Identifier
    /// - Hi123
    UppercaseIdentifier,

    /** Miscellaneous *************************************************************/

    /// # Custom Operator
    ///
    /// A custom operator is used in binary expressions. Valid syntax includes:
    ///
    /// - \+
    /// - \-
    /// - ++
    /// - |>
    /// - <|
    CustomOperator,

    /// # Whitespace
    ///
    /// Whitespace is invisible and includes the following characters:
    ///
    /// - '\t' | 9
    /// - '\n' | 10
    /// - '\v' | 11
    /// - '\f' | 12
    /// - '\r' | 13
    /// - ' '  | 32
    Whitespace,
}
