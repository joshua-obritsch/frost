use crate::node::*;
use crate::token::*;

/// Represents a parser.
pub struct Parser<'a> {
    pub cursor: usize,
    pub tokens: &'a Vec<Token<'a>>,
}

impl<'a> Parser<'a> {
    /// Creates a new parser.
    pub fn new(tokens: &'a Vec<Token<'a>>) -> Parser {
        Parser { cursor: 0, tokens }
    }

    /// Parses a stream of tokens.
    pub fn scan(&mut self) -> Vec<NodeType> {
        let nodes: Vec<NodeType> = Vec::new();

        loop {
            if self.end_of_stream() {
                break;
            }

            self.cursor += 1;
        }

        nodes
    }

    /// Checks if end of stream has been reached.
    fn end_of_stream(&self) -> bool {
        self.cursor == self.tokens.len()
    }
}
