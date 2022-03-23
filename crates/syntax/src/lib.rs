use lexer::TokenKind;
use num_derive::{FromPrimitive, ToPrimitive};
use num_traits::{FromPrimitive, ToPrimitive};
use rowan::Language;
use std::fmt;

#[derive(Clone, Copy, Debug, Eq, FromPrimitive, Hash, Ord, PartialEq, PartialOrd, ToPrimitive)]
pub enum SyntaxKind {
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
    VariableDef,
}

impl SyntaxKind {
    pub fn is_trivia(self) -> bool {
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

impl fmt::Display for SyntaxKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            SyntaxKind::If => "'if'",
            SyntaxKind::Then => "'then'",
            SyntaxKind::Else => "'else'",
            SyntaxKind::Case => "'case'",
            SyntaxKind::Of => "'of'",
            SyntaxKind::Let => "'let'",
            SyntaxKind::In => "'in'",
            SyntaxKind::Infix => "'infix'",
            SyntaxKind::Left => "'left'",
            SyntaxKind::Right => "'right'",
            SyntaxKind::Non => "'non'",
            SyntaxKind::Module => "'module'",
            SyntaxKind::Import => "'import'",
            SyntaxKind::Exposing => "'exposing'",
            SyntaxKind::As => "'as'",
            SyntaxKind::Where => "'where'",
            SyntaxKind::Type => "'type'",
            SyntaxKind::Alias => "'alias'",
            SyntaxKind::Underscore => "'_'",
            SyntaxKind::LBracket => "'['",
            SyntaxKind::RBracket => "']'",
            SyntaxKind::LBrace => "'{'",
            SyntaxKind::RBrace => "'}'",
            SyntaxKind::LParen => "'('",
            SyntaxKind::RParen => "')'",
            SyntaxKind::Comma => "','",
            SyntaxKind::DoubleDot => "'..'",
            SyntaxKind::Arrow => "'->'",
            SyntaxKind::Equals => "'='",
            SyntaxKind::Dot => "'.'",
            SyntaxKind::Backslash => "'\\'",
            SyntaxKind::Colon => "':'",
            SyntaxKind::Pipe => "'|'",
            SyntaxKind::Plus => "'+'",
            SyntaxKind::Minus => "'-'",
            SyntaxKind::Star => "'*'",
            SyntaxKind::Slash => "'/'",
            SyntaxKind::DoubleSlash => "'//'",
            SyntaxKind::Caret => "'^'",
            SyntaxKind::LineComment => "line comment",
            SyntaxKind::BlockComment => "block comment",
            SyntaxKind::IntLit => "integer literal",
            SyntaxKind::FloatLit => "floating-point literal",
            SyntaxKind::CharLit => "character literal",
            SyntaxKind::StrLit => "string literal",
            SyntaxKind::Ident => "identifier",
            SyntaxKind::Whitespace => "whitespace",
            _ => unreachable!(),
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum FrostLanguage {}

impl Language for FrostLanguage {
    type Kind = SyntaxKind;

    fn kind_from_raw(raw: rowan::SyntaxKind) -> Self::Kind {
        Self::Kind::from_u16(raw.0).unwrap()
    }

    fn kind_to_raw(kind: Self::Kind) -> rowan::SyntaxKind {
        rowan::SyntaxKind(kind.to_u16().unwrap())
    }
}

pub type SyntaxNode = rowan::SyntaxNode<FrostLanguage>;
