use crate::compiler::frontend::{
    err::FrontendErr,
    scanner::{
        span::Span,
        token::{Token, TokenKind},
    },
};

pub mod span;
pub mod token;

pub type ScannerResult = (Vec<Token>, Vec<FrontendErr>);
type ScanResult = Result<Token, FrontendErr>;

pub struct Scanner<'a> {
    source_id: u32,
    source: &'a str,

    line: u32,
    start: usize,
    current: usize,
}

impl<'a> Scanner<'a> {
    fn new(source_id: u32, source: &'a str) -> Self {
        return Scanner {
            source_id,
            source,
            line: 1,
            start: 0,
            current: 0,
        };
    }

    pub fn scan(source_id: u32, source: &'a str) -> ScannerResult {
        let mut scanner = Scanner::new(source_id, source);

        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        while scanner.has_more() {
            match scanner.scan_token() {
                Ok(token) => tokens.push(token),
                Err(err) => errors.push(err),
            }
        }

        (tokens, errors)
    }

    fn scan_token(&mut self) -> ScanResult {
        self.skip_whitespace();
        self.start = self.current;

        let Some(c) = self.advance() else {
            return Ok(Token::eof(self.make_span()));
        };

        let kind = match c {
            b'"' => return self.scan_string(),
            b'\'' => return self.scan_char(),
            b'0'..=b'9' => return self.scan_number(),
            b'a'..=b'z' | b'A'..=b'Z' | b'_' => return self.scan_identifier(),

            b'(' => TokenKind::LeftParen,
            b')' => TokenKind::RightParen,
            b'[' => TokenKind::LeftBracket,
            b']' => TokenKind::RightBracket,
            b'{' => TokenKind::LeftBrace,
            b'}' => TokenKind::RightBrace,
            b',' => TokenKind::Comma,
            b'.' => TokenKind::Dot,
            b'+' => TokenKind::Plus,
            b':' => TokenKind::Colon,
            b';' => TokenKind::Semicolon,
            b'/' => TokenKind::Slash,
            b'*' => TokenKind::Star,
            b'%' => TokenKind::Percent,

            b'!' => self.pick(b'=', TokenKind::BangEqual, TokenKind::Bang),
            b'=' => self.pick(b'=', TokenKind::EqualEqual, TokenKind::Equal),
            b'>' => self.pick(b'=', TokenKind::GreaterEqual, TokenKind::Greater),
            b'<' => self.pick(b'=', TokenKind::LessEqual, TokenKind::Less),
            b'&' => self.pick(b'&', TokenKind::And, TokenKind::Ampersand),
            b'|' => self.pick(b'|', TokenKind::Or, TokenKind::Pipe),
            b'-' => self.pick(b'>', TokenKind::Arrow, TokenKind::Minus),

            _ => {
                return Err(FrontendErr::new(
                    self.make_span(),
                    format!("Unknown character '{}'", c as char),
                ));
            }
        };

        Ok(Token::new(self.make_span(), kind))
    }

    fn skip_whitespace(&mut self) {
        loop {
            match self.peek() {
                Some(b' ' | b'\n' | b'\r' | b'\t') => {
                    self.advance();
                }
                Some(b'/') => {
                    if self.peek_next() != Some(b'/') {
                        return;
                    }
                    while self.peek().is_some_and(|c| c != b'\n') {
                        self.advance();
                    }
                }
                _ => return,
            }
        }
    }

    fn make_span(&self) -> Span {
        return Span {
            source_id: self.source_id,
            line: self.line,
            start: self.start as u32,
            len: (self.current - self.start) as u32,
        };
    }

    fn scan_char(&mut self) -> ScanResult {
        match self.advance() {
            None | Some(b'\'') => {
                return Err(FrontendErr::new(
                    self.make_span(),
                    "Empty or unterminated character literal".to_string(),
                ));
            }
            Some(c) => c,
        };

        if self.peek() != Some(b'\'') {
            return Err(FrontendErr::new(
                self.make_span(),
                "Unterminated character literal".to_string(),
            ));
        }
        self.advance();

        Ok(Token::char(self.make_span()))
    }

    fn scan_number(&mut self) -> ScanResult {
        while Self::is_digit(self.peek()) {
            self.advance();
        }

        let mut is_float = false;
        if self.peek() == Some(b'.') && Self::is_digit(self.peek_next()) {
            is_float = true;
            self.advance();
            while Self::is_digit(self.peek()) {
                self.advance();
            }
        }

        if self.peek() == Some(b'.') && Self::is_digit(self.peek_next()) {
            while Self::is_digit(self.peek()) || self.peek() == Some(b'.') {
                self.advance();
            }
            let lexeme = &self.source[self.start..self.current];
            return Err(FrontendErr::new(
                self.make_span(),
                format!("Invalid number '{lexeme}'"),
            ));
        }

        let span = self.make_span();
        if is_float {
            Ok(Token::float(span))
        } else {
            Ok(Token::integer(span))
        }
    }

    fn scan_string(&mut self) -> ScanResult {
        while self.peek().is_some_and(|c| c != b'"') {
            self.advance();
        }

        if self.peek() != Some(b'"') {
            return Err(FrontendErr::new(
                self.make_span(),
                "Unterminated string".to_string(),
            ));
        }
        self.advance();

        Ok(Token::string(self.make_span()))
    }

    fn scan_identifier(&mut self) -> ScanResult {
        while self
            .peek()
            .is_some_and(|c| c.is_ascii_alphanumeric() || c == b'_')
        {
            self.advance();
        }
        let lexeme = &self.source[self.start..self.current];
        Ok(Token::keyword(self.make_span(), lexeme))
    }

    fn peek(&self) -> Option<u8> {
        self.source.as_bytes().get(self.current).copied()
    }

    fn peek_next(&self) -> Option<u8> {
        self.source.as_bytes().get(self.current + 1).copied()
    }

    fn advance(&mut self) -> Option<u8> {
        let c = self.peek()?;
        self.current += 1;
        if c == b'\n' {
            self.line += 1
        }
        Some(c)
    }

    pub fn has_more(&self) -> bool {
        self.current < self.source.len()
    }

    fn pick(&mut self, expected: u8, then_kind: TokenKind, else_kind: TokenKind) -> TokenKind {
        if self.peek() == Some(expected) {
            self.advance();
            return then_kind;
        }

        else_kind
    }

    fn is_digit(c: Option<u8>) -> bool {
        matches!(c, Some(b'0'..=b'9'))
    }
}
