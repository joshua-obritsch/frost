mod token_kind;

pub use token_kind::TokenKind;

use logos::Logos;
use std::convert::TryFrom;
use std::ops::Range as StdRange;
use text_size::{TextRange, TextSize};

pub struct Lexer<'a> {
    inner: logos::Lexer<'a, TokenKind>,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            inner: TokenKind::lexer(input),
        }
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let kind = self.inner.next()?;
        let range = {
            let StdRange { end, start } = self.inner.span();
            let end = TextSize::try_from(end).unwrap();
            let start = TextSize::try_from(start).unwrap();

            TextRange::new(start, end)
        };
        let text = self.inner.slice();

        Some(Self::Item { kind, range, text })
    }
}

#[derive(Debug, PartialEq)]
pub struct Token<'a> {
    pub kind: TokenKind,
    pub range: TextRange,
    pub text: &'a str,
}
