use crate::node::*;
use lexer::token::*;

/// A parser for the Frost programming language.
pub struct Parser<'a> {
    /// A node representing the root node.
    pub nodes: Option<Node<'a>>,
    /// The current indentation level.
    indentation_level: usize,
    /// The indentation stack.
    indentation_stack: Vec<usize>,
    /// The current token index.
    index: usize,
    /// Indicates whether token is the first after indentation.
    is_first: bool,
    /// A list of tokens.
    tokens: Vec<Token<'a>>,
}

impl<'a> Parser<'a> {
    /// Instantiates a parser from a list of tokens.
    pub fn from_tokens(tokens: Vec<Token<'a>>) -> Parser {
        Parser {
            nodes: None,
            indentation_level: 0,
            indentation_stack: vec![0],
            index: 0,
            is_first: true,
            tokens: tokens,
        }
    }

    /// Parses a list of tokens.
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

    /// Parses a module declaration.
    fn parse_module_declaration(&mut self) -> Option<Node<'a>> {
        // Errors if indentation is found.
        if self.indentation_level > 0 {
            println!("Error: Too much indentation.");
        }

        // Consumes module keyword.
        self.take_token();

        // Errors if stream is exhausted or token is not indentation.
        if self.end_or_not(TokenType::Indentation) {
            println!("Error: Expected module name.");

            return None;
        }

        // Consumes indentation.
        self.take_token();

        // Parses and retrieves module name.
        let module_name = match self.parse_module_name() {
            Some(module_name) => module_name,
            None => return None,
        };

        // Errors if stream is not exhausted and newline is not found.
        if !self.end_of_stream() && *self.this_token() != TokenType::Newline {
            println!("Error: Expected newline.");

            return None;
        }

        // Stores a reference to imports.
        let mut imports: Vec<Node<'a>> = Vec::new();

        // Parses module body.
        loop {
            // Consumes whitespace.
            self.take_whitespace();

            // Breaks if stream is exhausted.
            if self.end_of_stream() {
                break;
            }

            match *self.this_token() {
                // Parses import if import keyword is found.
                TokenType::ImportKeyword => {
                    self.parse_import_declaration();
                }
                // Errors on unexpected token.
                _ => {
                    println!("Error: Expected import, datatype, type synonym or function.");

                    break;
                }
            }
        }

        println!("{}", String::from_utf8(module_name.clone()).unwrap());

        // parse imports
        // parse datatypes
        // parse type synonyms
        // parse functions

        return Some(Node::ModuleDeclaration {
            name: module_name,
            children: Vec::new(),
        });
    }

    fn parse_module_name(&mut self) -> Option<Vec<u8>> {
        // Errors if stream is exhausted.
        if self.end_of_stream() {
            println!("Error: Expected module name.");

            return None;
        }

        // Errors if invalid module head is found.
        if *self.this_token() != TokenType::UppercaseIdentifier {
            println!("Error: Invalid module name encountered.");

            return None;
        }

        // Stores a reference to the module name.
        let mut module_name = self.this_value().to_vec();

        // Consumes module head.
        self.take_token();

        // Consumes and captures module tail.
        loop {
            // Breaks if stream is exhausted or current token is newline.
            if self.end_or(TokenType::Newline) {
                break;
            }

            // Errors if current token is not period.
            if *self.this_token() != TokenType::Period {
                println!("Error: Invalid module name encountered.");

                return None;
            }

            // Appends period to module name.
            module_name.push(b'.');

            // Consumes period.
            self.take_token();

            // Errors if stream is exhausted or current token is not uppercase identifier.
            if self.end_or_not(TokenType::UppercaseIdentifier) {
                println!("Error: Invalid module name encountered.");

                return None;
            }

            // Appends uppercase identifier to module name.
            module_name.append(&mut self.this_value().to_vec());

            // Consumes uppercase identifier.
            self.take_token();
        }

        Some(module_name)
    }

    /// Parses an import declaration.
    fn parse_import_declaration(&mut self) -> Option<Node<'a>> {
        // Errors if indentation is found.
        if self.indentation_level > 0 {
            println!("Error: Too much indentation.");
        }

        // Consumes import keyword.
        self.take_token();

        // Errors if stream is exhausted or token is not indentation.
        if self.end_or_not(TokenType::Indentation) {
            println!("Error: Expected module name.");

            return None;
        }

        // Consumes indentation.
        self.take_token();

        // Parses and retrieves module name.
        let module_name = match self.parse_module_name() {
            Some(module_name) => module_name,
            None => return None,
        };

        // Ejects if stream is exhausted or token is newline.
        if self.end_or(TokenType::Newline) {
            return Some(Node::ImportDeclaration {
                module_name,
                qualified_name: None,
                imports: None,
            });
        }

        // Errors if token is not indentation.
        if *self.this_token() != TokenType::Indentation {
            println!("Error: Expected qualified alias or list of functions.");

            return None;
        }

        // Parses and retrieves qualified name.
        let qualified_name = self.parse_qualified_name();

        // Errors if stream is not exhausted and newline is not found.
        if !self.end_of_stream() && *self.this_token() != TokenType::Newline {
            println!("Error: Expected newline.");

            return None;
        }

        // Consumes indentation.
        self.take_token();

        None
    }

    fn parse_qualified_name(&mut self) -> Option<Node<'a>> {
        // Ejects if stream is exhausted or token is not indentation.
        if self.end_or_not(TokenType::Indentation) {
            return None;
        }

        // Consumes indentation.
        self.take_token();

        // Errors if token is not as keyword.
        if *self.this_token() != TokenType::AsKeyword {
            println!("Error: Expected as keyword.");

            return None;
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

    #[inline(always)]
    fn end_or(&self, token_type: TokenType) -> bool {
        self.index == self.tokens.len() || self.tokens[self.index].type_ == token_type
    }

    #[inline(always)]
    fn end_or_not(&self, token_type: TokenType) -> bool {
        self.index == self.tokens.len() || self.tokens[self.index].type_ != token_type
    }

    fn unexpected_end(&self) -> bool {
        self.end_of_stream() || self.noncontinuous_indentation()
    }

    fn noncontinuous_indentation(&self) -> bool {
        if !self.is_first {
            return false;
        }

        match self.indentation_stack.last() {
            Some(expected_indentation) => {
                if self.indentation_level > *expected_indentation {
                    false
                } else {
                    true
                }
            }
            None => true,
        }
    }

    #[inline(always)]
    fn is_whitespace(&self) -> bool {
        *self.this_token() == TokenType::Indentation || *self.this_token() == TokenType::Newline
    }

    /// Consumes whitespace tokens.
    fn take_whitespace(&mut self) {
        self.is_first = false;

        loop {
            // Breaks if stream is exhausted or token is non-whitespace.
            if self.end_of_stream() || !self.is_whitespace() {
                break;
            }

            // Increments indentation level.
            if *self.this_token() == TokenType::Indentation {
                self.indentation_level += self.this_value().len();
            // Resets indentation level.
            } else if *self.this_token() == TokenType::Newline {
                self.indentation_level = 0;
                self.is_first = true;
            }

            // Consumes token.
            self.index += 1;
        }
    }
}
