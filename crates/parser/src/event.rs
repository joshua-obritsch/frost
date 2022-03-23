use crate::parser::ParseError;
use lexer::TokenKind;

#[derive(Debug, PartialEq)]
pub(crate) enum Event {
    AddToken,
    Error(ParseError),
    FinishNode,
    Placeholder,
    StartNode {
        forward_parent: Option<usize>,
        kind: TokenKind,
    },
}
