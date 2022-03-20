use crate::lexer::SyntaxKind;
use smol_str::SmolStr;

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Event {
    AddToken {
        kind: SyntaxKind,
        text: SmolStr,
    },
    FinishNode,
    Placeholder,
    StartNode {
        forward_parent: Option<usize>,
        kind: SyntaxKind,
    },
}
