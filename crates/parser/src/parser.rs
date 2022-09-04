use lexer::token::*;

pub struct Parser<'a> {
    index: usize,
    tokens: Vec<Token<'a>>,
}

impl<'a> Parser<'a> {
    pub fn from_tokens(tokens: Vec<Token<'a>>) -> Parser {
        Parser {
            index: 0,
            tokens: tokens,
        }
    }

    pub fn parse(&mut self) {
        loop {
            if self.index >= self.tokens.len() {
                break;
            }

            println!("{:?}", self.tokens[self.index]);

            self.index += 1;
        }
    }
}
