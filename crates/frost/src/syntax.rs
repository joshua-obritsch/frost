use lexer::TokenKind;
use num_derive::{FromPrimitive, ToPrimitive};
use num_traits::{FromPrimitive, ToPrimitive};
use rowan::Language;

#[derive(Clone, Copy, Debug, Eq, FromPrimitive, Hash, Ord, PartialEq, PartialOrd, ToPrimitive)]
pub(crate) enum SyntaxKind {
    If,
    Then,
    Else,
    Case,
    Of,
    Let,
    In,
    Infix,
    Left,
    Right,
    Non,
    Module,
    Import,
    Exposing,
    As,
    Where,
    Type,
    Alias,
    Underscore,
    LBracket,
    RBracket,
    LBrace,
    RBrace,
    LParen,
    RParen,
    Comma,
    DoubleDot,
    Arrow,
    Equals,
    Dot,
    Backslash,
    Colon,
    Pipe,
    Plus,
    Minus,
    Star,
    Slash,
    DoubleSlash,
    Caret,
    LineComment,
    BlockComment,
    IntLit,
    FloatLit,
    CharLit,
    StrLit,
    Ident,
    Whitespace,
    Error,
    Root,
    InfixExpr,
    PrefixExpr,
    ParenExpr,
    VariableRef,
    Literal,
}

impl SyntaxKind {
    pub(crate) fn is_trivia(self) -> bool {
        matches!(
            self,
            Self::Whitespace | Self::LineComment | Self::BlockComment,
        )
    }
}

impl From<TokenKind> for SyntaxKind {
    fn from(token_kind: TokenKind) -> Self {
        match token_kind {
            TokenKind::If => Self::If,
            TokenKind::Then => Self::Then,
            TokenKind::Else => Self::Else,
            TokenKind::Case => Self::Case,
            TokenKind::Of => Self::Of,
            TokenKind::Let => Self::Let,
            TokenKind::In => Self::In,
            TokenKind::Infix => Self::Infix,
            TokenKind::Left => Self::Left,
            TokenKind::Right => Self::Right,
            TokenKind::Non => Self::Non,
            TokenKind::Module => Self::Module,
            TokenKind::Import => Self::Import,
            TokenKind::Exposing => Self::Exposing,
            TokenKind::As => Self::As,
            TokenKind::Where => Self::Where,
            TokenKind::Type => Self::Type,
            TokenKind::Alias => Self::Alias,
            TokenKind::Underscore => Self::Underscore,
            TokenKind::LBracket => Self::LBracket,
            TokenKind::RBracket => Self::RBracket,
            TokenKind::LBrace => Self::LBrace,
            TokenKind::RBrace => Self::RBrace,
            TokenKind::LParen => Self::LParen,
            TokenKind::RParen => Self::RParen,
            TokenKind::Comma => Self::Comma,
            TokenKind::DoubleDot => Self::DoubleDot,
            TokenKind::Arrow => Self::Arrow,
            TokenKind::Equals => Self::Equals,
            TokenKind::Dot => Self::Dot,
            TokenKind::Backslash => Self::Backslash,
            TokenKind::Colon => Self::Colon,
            TokenKind::Pipe => Self::Pipe,
            TokenKind::Plus => Self::Plus,
            TokenKind::Minus => Self::Minus,
            TokenKind::Star => Self::Star,
            TokenKind::Slash => Self::Slash,
            TokenKind::DoubleSlash => Self::DoubleSlash,
            TokenKind::Caret => Self::Caret,
            TokenKind::LineComment => Self::LineComment,
            TokenKind::BlockComment => Self::BlockComment,
            TokenKind::IntLit => Self::IntLit,
            TokenKind::FloatLit => Self::FloatLit,
            TokenKind::CharLit => Self::CharLit,
            TokenKind::StrLit => Self::StrLit,
            TokenKind::Ident => Self::Ident,
            TokenKind::Whitespace => Self::Whitespace,
            TokenKind::Error => Self::Error,
            TokenKind::Root => Self::Root,
            TokenKind::InfixExpr => Self::InfixExpr,
            TokenKind::PrefixExpr => Self::PrefixExpr,
            TokenKind::ParenExpr => Self::ParenExpr,
            TokenKind::VariableRef => Self::VariableRef,
            TokenKind::Literal => Self::Literal,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub(crate) enum FrostLanguage {}

impl Language for FrostLanguage {
    type Kind = SyntaxKind;

    fn kind_from_raw(raw: rowan::SyntaxKind) -> Self::Kind {
        Self::Kind::from_u16(raw.0).unwrap()
    }

    fn kind_to_raw(kind: Self::Kind) -> rowan::SyntaxKind {
        rowan::SyntaxKind(kind.to_u16().unwrap())
    }
}

pub(crate) type SyntaxNode = rowan::SyntaxNode<FrostLanguage>;
