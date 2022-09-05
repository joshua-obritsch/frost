use crate::node::*;
use lexer::token::*;

pub struct Parser<'a> {
    pub nodes: Option<Node<'a>>,
    index: usize,
    tokens: Vec<Token<'a>>,
}

impl<'a> Parser<'a> {
    pub fn from_tokens(tokens: Vec<Token<'a>>) -> Parser {
        Parser {
            index: 0,
            tokens: tokens,
            nodes: None,
        }
    }

    pub fn parse(&mut self) {
        if self.tokens.len() == 0 {
            return;
        }

        self.nodes = self.parse_module();
    }

    fn parse_module(&mut self) -> Option<Node<'a>> {
        if *self.this_token() == TokenType::ModuleKeyword {
            if self.end_of_stream() {
                println!("Error: Expected module name.");
            }

            self.take_token();

            if *self.this_token() != TokenType::UppercaseIdentifier {
                println!("Error: Expected module name.");
            }

            self.take_token();
            self.take_while_whitespace();

            println!("{:?}", *self.this_token());

            // parse imports
            // parse datatypes
            // parse type synonyms
            // parse functions

            return Some(Node::ModuleDefinition {
                name: self.this_value(),
                children: Vec::new(),
            });
        }

        None
    }

    #[inline(always)]
    fn this_token(&self) -> &TokenType {
        &self.tokens[self.index].type_
    }

    #[inline(always)]
    fn this_value(&self) -> &'a [u8] {
        self.tokens[self.index].value
    }

    #[inline(always)]
    fn take_token(&mut self) {
        self.index += 1;
    }

    #[inline(always)]
    fn end_of_stream(&self) -> bool {
        self.index == self.tokens.len()
    }

    /// Consumes whitespace tokens given a condition.
    fn take_while_whitespace(&mut self) -> &mut Parser<'a> {
        loop {
            // Breaks if stream is exhausted or token is non-whitespace.
            if self.end_of_stream()
                || *self.this_token() != TokenType::Indentation
                    && *self.this_token() != TokenType::Newline
            {
                break;
            }

            // Consumes token.
            self.take_token();
        }

        self
    }
}
