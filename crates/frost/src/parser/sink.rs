use super::event::Event;
use crate::lexer::{SyntaxKind, Token};
use crate::syntax::FrostLanguage;
use rowan::{GreenNode, GreenNodeBuilder, Language};
use smol_str::SmolStr;
use std::mem;

pub(super) struct Sink<'t, 'input> {
    builder: GreenNodeBuilder<'static>,
    cursor: usize,
    events: Vec<Event>,
    tokens: &'t [Token<'input>],
}

impl<'t, 'input> Sink<'t, 'input> {
    pub(super) fn new(tokens: &'t [Token<'input>], events: Vec<Event>) -> Self {
        Self {
            builder: GreenNodeBuilder::new(),
            cursor: 0,
            events,
            tokens,
        }
    }

    pub(super) fn finish(mut self) -> GreenNode {
        for idx in 0..self.events.len() {
            match mem::replace(&mut self.events[idx], Event::Placeholder) {
                Event::AddToken { kind, text } => self.token(kind, text),
                Event::FinishNode => self.builder.finish_node(),
                Event::Placeholder => {}
                Event::StartNode {
                    kind,
                    forward_parent,
                } => {
                    let mut kinds = vec![kind];
                    let mut idx = idx;
                    let mut forward_parent = forward_parent;

                    while let Some(fp) = forward_parent {
                        idx += fp;

                        forward_parent = if let Event::StartNode {
                            kind,
                            forward_parent,
                        } =
                            mem::replace(&mut self.events[idx], Event::Placeholder)
                        {
                            kinds.push(kind);

                            forward_parent
                        } else {
                            unreachable!();
                        };
                    }

                    for kind in kinds.into_iter().rev() {
                        self.builder.start_node(FrostLanguage::kind_to_raw(kind));
                    }
                }
            }

            self.eat_trivia();
        }

        self.builder.finish()
    }

    fn eat_trivia(&mut self) {
        while let Some(token) = self.tokens.get(self.cursor) {
            if !token.kind.is_trivia() {
                break;
            }

            self.token(token.kind, token.text.into());
        }
    }

    fn token(&mut self, kind: SyntaxKind, text: SmolStr) {
        self.builder.token(FrostLanguage::kind_to_raw(kind), &text);
        self.cursor += 1;
    }
}
