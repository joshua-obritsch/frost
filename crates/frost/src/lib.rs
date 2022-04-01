#[derive(Debug, PartialEq)]
enum TokenType {
    Identifier, // [A-Z_a-z][0-9A-Z_a-z]*

    // Single-Character Symbols
    Backslash,    // \
    Colon,        // :
    Comma,        // ,
    Dot,          // .
    DoubleQuote,  // "
    Equals,       // =
    LeftBrace,    // {
    LeftBracket,  // [
    LeftParen,    // (
    Minus,        // -
    RightBrace,   // }
    RightBracket, // ]
    RightParen,   // )
    SingleQuote,  // '
    Underscore,   // _
    VerticalPipe, // |

    // Double-Character Symbols
    Arrow,     // ->
    DoubleDot, // ..

    // Invalid or Unexpected Character
    Error,
}

struct Lexer<'a> {
    cursor: usize,
    text: &'a [u8],
}

impl<'a> Lexer<'a> {
    fn new(text: &'a str) -> Lexer {
        Lexer {
            cursor: 0,
            text: text.as_bytes(),
        }
    }

    fn peek(&self) -> TokenType {
        let start_pos = self.cursor;
        let next_char = self.text[self.cursor];

        if next_char.is_alpha() || next_char.is_underscore() {
            return TokenType::Ident;
        }

        TokenType::Error
    }
}

trait U8Extensions {
    fn is_alnum(&self) -> bool;
    fn is_alpha(&self) -> bool;
    fn is_digit(&self) -> bool;
    fn is_lower(&self) -> bool;
    fn is_symbol(&self) -> bool;
    fn is_underscore(&self) -> bool;
    fn is_upper(&self) -> bool;
    fn is_whitespace(&self) -> bool;
}

impl U8Extensions for u8 {
    fn is_alnum(&self) -> bool {
        self.is_alpha() || self.is_digit()
    }

    fn is_alpha(&self) -> bool {
        self.is_lower() || self.is_upper()
    }

    fn is_digit(&self) -> bool {
        *self > 47 && *self < 58
    }

    fn is_lower(&self) -> bool {
        *self > 96 && *self < 123
    }

    fn is_underscore(&self) -> bool {
        *self == 95
    }

    fn is_upper(&self) -> bool {
        *self > 63 && *self < 91
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn penis() {
        let lexer = Lexer::new("hi");

        assert_eq!(lexer.peek(), TokenType::Ident);
    }
}
