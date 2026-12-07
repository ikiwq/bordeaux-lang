use std::fmt;

use crate::compiler::frontend::{
    scanner::{span::Span, token::TokenKind::EqualEqual},
    source::SourceManager,
};

#[derive(Clone, Copy)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

impl Token {
    pub fn new(span: Span, kind: TokenKind) -> Self {
        Token { span, kind }
    }

    pub fn eof(span: Span) -> Self {
        Token {
            span,
            kind: TokenKind::Eof,
        }
    }

    pub fn char(span: Span) -> Self {
        Token {
            span,
            kind: TokenKind::Char,
        }
    }

    pub fn string(span: Span) -> Self {
        Token {
            span,
            kind: TokenKind::String,
        }
    }

    pub fn float(span: Span) -> Self {
        Token {
            span,
            kind: TokenKind::Float,
        }
    }

    pub fn integer(span: Span) -> Self {
        Token {
            span,
            kind: TokenKind::Integer,
        }
    }

    pub fn keyword<'a>(span: Span, keyword: &'a str) -> Self {
        Token {
            span,
            kind: TokenKind::from_identifier(keyword),
        }
    }

    pub fn lexeme<'a>(&self) -> &'static str {
        let start = self.span.start as usize;
        let end = start + self.span.len as usize;

        let source = SourceManager::get_source(self.span.source_id).unwrap();
        &source.content[start..end]
    }
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let pos = format!("{}:{}", self.span.line, self.span.start);

        write!(f, "{pos:<12}{:<12}", format!("{}", self.kind))?;

        let lexeme = self.lexeme();
        match self.kind {
            TokenKind::Identifier | TokenKind::Integer | TokenKind::Float | TokenKind::Char => {
                write!(f, " {lexeme}")
            }
            TokenKind::String => write!(f, " {lexeme:?}"),
            _ => Ok(()),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    LeftParen,
    RightParen,
    LeftBracket,
    RightBracket,
    LeftBrace,
    RightBrace,
    Comma,
    Dot,
    Minus,
    Plus,
    Colon,
    Semicolon,
    Slash,
    Star,
    Ampersand,
    Pipe,

    Bang,
    BangEqual,
    Equal,
    EqualEqual,
    Greater,
    GreaterEqual,
    Less,
    LessEqual,
    Percent,
    Arrow,

    Identifier,
    String,
    Integer,
    Float,
    Char,
    False,
    True,

    Import,
    Extern,
    Pub,
    Let,
    Fun,
    If,
    Else,
    Or,
    And,
    While,
    For,
    Break,
    Continue,
    Return,

    Eof,
}

impl TokenKind {
    pub fn from_identifier(lexeme: &str) -> Self {
        match lexeme {
            "import" => TokenKind::Import,
            "break" => TokenKind::Break,
            "continue" => TokenKind::Continue,
            "else" => TokenKind::Else,
            "extern" => TokenKind::Extern,
            "false" => TokenKind::False,
            "for" => TokenKind::For,
            "fun" => TokenKind::Fun,
            "if" => TokenKind::If,
            "let" => TokenKind::Let,
            "pub" => TokenKind::Pub,
            "return" => TokenKind::Return,
            "true" => TokenKind::True,
            "while" => TokenKind::While,
            _ => TokenKind::Identifier,
        }
    }

    pub fn or() -> &'static [TokenKind] {
        &[TokenKind::Or]
    }

    pub fn and() -> &'static [TokenKind] {
        &[TokenKind::And]
    }

    pub fn equality() -> &'static [TokenKind] {
        &[TokenKind::BangEqual, EqualEqual]
    }

    pub fn comparison() -> &'static [TokenKind] {
        &[
            TokenKind::Less,
            TokenKind::LessEqual,
            TokenKind::Greater,
            TokenKind::GreaterEqual,
        ]
    }

    pub fn term() -> &'static [TokenKind] {
        &[TokenKind::Plus, TokenKind::Minus]
    }

    pub fn factor() -> &'static [TokenKind] {
        &[TokenKind::Star, TokenKind::Slash, TokenKind::Percent]
    }

    pub fn unary() -> &'static [TokenKind] {
        &[TokenKind::Bang, TokenKind::Minus]
    }
}

impl fmt::Display for TokenKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            TokenKind::LeftParen => "(",
            TokenKind::RightParen => ")",
            TokenKind::LeftBracket => "[",
            TokenKind::RightBracket => "]",
            TokenKind::LeftBrace => "{",
            TokenKind::RightBrace => "}",
            TokenKind::Comma => ",",
            TokenKind::Dot => ".",
            TokenKind::Minus => "-",
            TokenKind::Plus => "+",
            TokenKind::Colon => ":",
            TokenKind::Semicolon => ";",
            TokenKind::Slash => "/",
            TokenKind::Star => "*",
            TokenKind::Ampersand => "&",
            TokenKind::Pipe => "|",

            TokenKind::Bang => "!",
            TokenKind::BangEqual => "!=",
            TokenKind::Equal => "=",
            TokenKind::EqualEqual => "==",
            TokenKind::Greater => ">",
            TokenKind::GreaterEqual => ">=",
            TokenKind::Less => "<",
            TokenKind::LessEqual => "<=",
            TokenKind::Percent => "%",
            TokenKind::Arrow => "->",

            TokenKind::Identifier => "identifier",
            TokenKind::String => "string",
            TokenKind::Integer => "integer",
            TokenKind::Float => "float",
            TokenKind::Char => "char",
            TokenKind::False => "false",
            TokenKind::True => "true",

            TokenKind::Import => "import",
            TokenKind::Extern => "extern",
            TokenKind::Pub => "pub",
            TokenKind::Let => "let",
            TokenKind::Fun => "fun",
            TokenKind::If => "if",
            TokenKind::Else => "else",
            TokenKind::Or => "or",
            TokenKind::And => "and",
            TokenKind::While => "while",
            TokenKind::For => "for",
            TokenKind::Break => "break",
            TokenKind::Continue => "continue",
            TokenKind::Return => "return",

            TokenKind::Eof => "end of file",
        };
        f.write_str(s)
    }
}
