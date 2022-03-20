use crate::syntax::SyntaxKind;

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Event {
    AddToken,
    FinishNode,
    Placeholder,
    StartNode {
        forward_parent: Option<usize>,
        kind: SyntaxKind,
    },
}
