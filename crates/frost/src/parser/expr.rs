use super::Parser;
use crate::lexer::SyntaxKind;

enum InfixOp {
    Add,
    Sub,
    Mul,
    FDiv,
    IDiv,
}

impl InfixOp {
    fn binding_power(&self) -> (u8, u8) {
        match self {
            Self::Add | Self::Sub => (1, 2),
            Self::Mul | Self::FDiv | Self::IDiv => (3, 4),
        }
    }
}

enum PrefixOp {
    Neg,
}

impl PrefixOp {
    fn binding_power(&self) -> ((), u8) {
        match self {
            Self::Neg => ((), 5),
        }
    }
}

pub(super) fn expr(p: &mut Parser) {
    expr_binding_power(p, 0);
}

fn expr_binding_power(p: &mut Parser, minimum_binding_power: u8) {
    let checkpoint = p.checkpoint();

    match p.peek() {
        Some(SyntaxKind::IntLit) | Some(SyntaxKind::Ident) => p.bump(),
        Some(SyntaxKind::SubOp) => {
            let op = PrefixOp::Neg;
            let ((), right_binding_power) = op.binding_power();

            p.bump();

            p.start_node_at(checkpoint, SyntaxKind::PrefixExpr);
            expr_binding_power(p, right_binding_power);
            p.finish_node();
        }
        _ => {}
    }

    loop {
        let op = match p.peek() {
            Some(SyntaxKind::AddOp) => InfixOp::Add,
            Some(SyntaxKind::SubOp) => InfixOp::Sub,
            Some(SyntaxKind::MulOp) => InfixOp::Mul,
            Some(SyntaxKind::FDivOp) => InfixOp::FDiv,
            Some(SyntaxKind::IDivOp) => InfixOp::IDiv,
            _ => return,
        };

        let (left_binding_power, right_binding_power) = op.binding_power();

        if left_binding_power < minimum_binding_power {
            return;
        }

        p.bump();

        p.start_node_at(checkpoint, SyntaxKind::BinaryExpr);
        expr_binding_power(p, right_binding_power);
        p.finish_node();
    }
}

#[cfg(test)]
mod tests {
    use super::super::check;
    use expect_test::expect;

    #[test]
    fn parse_numeric_literal() {
        check(
            "123",
            expect![[r#"
                Root@0..3
                  IntLit@0..3 "123"
            "#]],
        );
    }

    #[test]
    fn parse_binding_usage() {
        check(
            "counter",
            expect![[r#"
                Root@0..7
                  Ident@0..7 "counter"
            "#]],
        );
    }

    #[test]
    fn parse_simple_binary_expression() {
        check(
            "1+2",
            expect![[r#"
                Root@0..3
                  BinaryExpr@0..3
                    IntLit@0..1 "1"
                    AddOp@1..2 "+"
                    IntLit@2..3 "2"
            "#]],
        );
    }

    #[test]
    fn parse_left_associative_binary_expression() {
        check(
            "1+2+3+4",
            expect![[r#"
                Root@0..7
                  BinaryExpr@0..7
                    BinaryExpr@0..5
                      BinaryExpr@0..3
                        IntLit@0..1 "1"
                        AddOp@1..2 "+"
                        IntLit@2..3 "2"
                      AddOp@3..4 "+"
                      IntLit@4..5 "3"
                    AddOp@5..6 "+"
                    IntLit@6..7 "4"
            "#]],
        );
    }

    #[test]
    fn parse_binary_expression_with_mixed_binding_power() {
        check(
            "1+2*3-4",
            expect![[r#"
                Root@0..7
                  BinaryExpr@0..7
                    BinaryExpr@0..5
                      IntLit@0..1 "1"
                      AddOp@1..2 "+"
                      BinaryExpr@2..5
                        IntLit@2..3 "2"
                        MulOp@3..4 "*"
                        IntLit@4..5 "3"
                    SubOp@5..6 "-"
                    IntLit@6..7 "4"
            "#]],
        );
    }

    #[test]
    fn parse_negation() {
        check(
            "-10",
            expect![[r#"
                Root@0..3
                  PrefixExpr@0..3
                    SubOp@0..1 "-"
                    IntLit@1..3 "10"
            "#]],
        );
    }

    #[test]
    fn negation_has_higher_binding_power_than_infix_operators() {
        check(
            "-20+20",
            expect![[r#"
                Root@0..6
                  BinaryExpr@0..6
                    PrefixExpr@0..3
                      SubOp@0..1 "-"
                      IntLit@1..3 "20"
                    AddOp@3..4 "+"
                    IntLit@4..6 "20"
            "#]],
        );
    }
}
