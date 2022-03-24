mod event;
mod grammar;
mod parser;
mod sink;
mod source;

use crate::parser::{ParseError, Parser};
use lexer::Lexer;
use rowan::GreenNode;
use sink::Sink;
use source::Source;
use syntax::SyntaxNode;

pub struct Parse {
    errors: Vec<ParseError>,
    green_node: GreenNode,
}

impl Parse {
    pub fn debug_tree(&self) -> String {
        let mut s = String::new();
        let tree = format!("{:#?}", self.syntax());

        if self.errors.len() > 0 {
            s.push_str(&tree[0..tree.len() - 1]);
        } else {
            s.push_str(&tree[0..tree.len()]);
        }

        for error in &self.errors {
            s.push_str(&format!("\n{}", error));
        }

        if self.errors.len() > 0 {
            s.push_str(&format!("\n"));
        }

        s
    }

    pub fn syntax(&self) -> SyntaxNode {
        SyntaxNode::new_root(self.green_node.clone())
    }
}

pub fn parse(input: &str) -> Parse {
    let tokens: Vec<_> = Lexer::new(input).collect();
    let source = Source::new(&tokens);
    let parser = Parser::new(source);
    let events = parser.parse();
    let sink = Sink::new(&tokens, events);

    sink.finish()
}

#[cfg(test)]
fn check(input: &str, expected_tree: expect_test::Expect) {
    let parse = parse(input);

    expected_tree.assert_eq(&parse.debug_tree());
}
