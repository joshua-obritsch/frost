use crate::lexer::SyntaxKind;
use smol_str::SmolStr;

#[derive(Clone, Debug)]
pub(super) enum Event {
    StartNode { kind: SyntaxKind },
    StartNodeAt { checkpoint: usize, kind: SyntaxKind },
    AddToken { kind: SyntaxKind, text: SmolStr },
    FinishNode,
}
