use syntax::SyntaxKind;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Event {
    AddToken,
    FinishNode,
    Placeholder,
    StartNode {
        forward_parent: Option<usize>,
        kind: SyntaxKind,
    },
}
