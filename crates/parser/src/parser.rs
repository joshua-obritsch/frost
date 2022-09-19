use crate::node::*;
use lexer::token::*;

pub struct Parser<'a> {
    pub nodes: Option<Node<'a>>,
    indentation_level: usize,
    index: usize,
    tokens: Vec<Token<'a>>,
}

impl<'a> Parser<'a> {
    pub fn from_tokens(tokens: Vec<Token<'a>>) -> Parser {
        Parser {
            index: 0,
            indentation_level: 0,
            tokens: tokens,
            nodes: None,
        }
    }

    pub fn parse(&mut self) {
        // Ejects if nothing to parse.
        if self.tokens.len() == 0 {
            return;
        }

        // Consumes unnecessary whitespace.
        self.take_whitespace();

        // Ejects if nothing left to parse.
        if self.end_of_stream() {
            return;
        }

        if *self.this_token() == TokenType::ModuleKeyword {
            self.nodes = self.parse_module_declaration();
        }

        // parse module
        //   parse module declaration
        //   parse import declarations
        //   parse function and type declarations

        //self.nodes = self.parse_module();
    }

    fn parse_module_declaration(&mut self) -> Option<Node<'a>> {
        if self.indentation_level > 0 {
            println!("Error: Too much indentation.");
        }

        self.take_token();

        if self.end_of_stream() {
            println!("Error: Expected module name.");

            return None;
        }

        if *self.this_token() != TokenType::UppercaseIdentifier {
            println!("Error: Invalid module name encountered.");
        }

        self.take_token();

        if self.end_of_stream() {
            println!("Error: Expected 'exposing' keyword.");

            return None;
        }

        if *self.this_token() != TokenType::ExposingKeyword {
            println!("Error: Expected 'exposing' keyword.");
        }

        self.take_token();

        println!("{:?}", *self.this_token());

        // parse imports
        // parse datatypes
        // parse type synonyms
        // parse functions

        return Some(Node::ModuleDeclaration {
            name: b"hello",
            children: Vec::new(),
        });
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
        self.take_whitespace();
    }

    #[inline(always)]
    fn end_of_stream(&self) -> bool {
        self.index == self.tokens.len()
    }

    #[inline(always)]
    fn is_whitespace(&self) -> bool {
        *self.this_token() == TokenType::Indentation || *self.this_token() == TokenType::Newline
    }

    /// Consumes whitespace tokens.
    fn take_whitespace(&mut self) {
        loop {
            // Breaks if stream is exhausted or token is non-whitespace.
            if self.end_of_stream() || !self.is_whitespace() {
                break;
            }

            if *self.this_token() == TokenType::Indentation {
                self.indentation_level += self.this_value().len();
            } else if *self.this_token() == TokenType::Newline {
                self.indentation_level = 0;
            }

            // Consumes token.
            self.index += 1;
        }
    }
}
