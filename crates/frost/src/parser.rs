use crate::node::*;
use crate::token::*;

pub struct Parser<'a> {
    cursor: usize,
    tokens: &'a Vec<Token<'a>>,
}

impl<'a> Parser<'a> {
    fn new(tokens: &'a Vec<Token<'a>>) -> Parser {
        Parser { cursor: 0, tokens }
    }

    fn scan(&mut self) -> Vec<NodeType> {
        let nodes: Vec<NodeType> = Vec::new();

        loop {
            if self.end_of_stream() {
                break;
            }

            self.cursor += 1;
        }

        nodes
    }

    fn end_of_stream(&self) -> bool {
        self.cursor == self.tokens.len()
    }
}
