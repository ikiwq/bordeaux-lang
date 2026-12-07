use crate::compiler::frontend::{
    ast::{
        expression::{Expression, ExpressionKind, Literal},
        statement::*,
        ty::Ty,
    },
    err::FrontendErr,
    scanner::token::{
        Token,
        TokenKind::{self},
    },
};

pub mod expression;
pub mod statement;
pub mod ty;

type Result<T> = std::result::Result<T, FrontendErr>;

pub struct AstParser {
    current: usize,
    tokens: Vec<Token>,
}

const MAX_PARAMS: usize = 255;

impl AstParser {
    fn new(tokens: Vec<Token>) -> Self {
        AstParser { current: 0, tokens }
    }

    pub fn parse(tokens: Vec<Token>) -> (Vec<Box<Statement>>, Vec<FrontendErr>) {
        let mut parser = AstParser::new(tokens);

        let mut statements = Vec::new();
        let mut errors = Vec::new();

        while parser.has_more() {
            match parser.stmt_global() {
                Ok(stmt) => statements.push(stmt),
                Err(err) => {
                    errors.push(err);
                    parser.recover();
                }
            };
        }

        (statements, errors)
    }

    fn recover(&mut self) {
        while self.has_more() {
            match self.peek().kind {
                TokenKind::Fun => break,
                TokenKind::Semicolon | TokenKind::RightBracket => {
                    self.advance();
                    break;
                }
                _ => {
                    self.advance();
                }
            }
        }
    }

    fn stmt_global(&mut self) -> Result<Box<Statement>> {
        let token = self.peek();
        match token.kind {
            TokenKind::Import => self.stmt_import(),
            TokenKind::Pub | TokenKind::Extern | TokenKind::Fun => self.stmt_fun(),
            _ => Err(FrontendErr::new(
                token.span,
                format!("Expected global statement, found {} instead", token.kind),
            )),
        }
    }

    fn stmt_scoped(&mut self) -> Result<Box<Statement>> {
        match self.peek().kind {
            TokenKind::If => self.stmt_if(),
            TokenKind::Let => self.stmt_var(),
            TokenKind::For => self.stmt_for(),
            TokenKind::While => self.stmt_while(),
            TokenKind::Fun => self.stmt_fun(),
            TokenKind::Return => self.stmt_return(),
            TokenKind::LeftBrace => self.stmt_block(),
            TokenKind::Break => self.stmt_break(),
            TokenKind::Continue => self.stmt_continue(),
            _ => self.stmt_expr(),
        }
    }

    fn stmt_import(&mut self) -> Result<Box<Statement>> {
        let keyword = self.expect(TokenKind::Import)?;

        let mut path = Vec::new();
        path.push(self.expect(TokenKind::Identifier)?);

        loop {
            if !self.consume(TokenKind::Dot) {
                break;
            }

            let next = self.peek();
            match next.kind {
                TokenKind::Identifier => {
                    path.push(self.advance());
                }
                TokenKind::LeftBrace | TokenKind::Star => break,
                _ => {
                    return Err(FrontendErr::new(
                        next.span,
                        format!(
                            "Expected identifier, \"{{\" or \"*\" after \".\", found \"{}\" instead",
                            next.kind
                        ),
                    ));
                }
            }
        }

        let import_stmt = StatementKind::Import(ImportStmt {
            path,
            kind: self.stmt_import_kind()?,
        });
        let semi = self.expect(TokenKind::Semicolon)?;

        Ok(Box::from(Statement {
            span: keyword.span.join(semi.span),
            kind: import_stmt,
        }))
    }

    fn stmt_import_kind(&mut self) -> Result<ImportKind> {
        let peek = self.peek();
        match &peek.kind {
            TokenKind::Semicolon => Ok(ImportKind::Qualified),
            TokenKind::LeftBrace => {
                self.advance();

                let mut symbols = Vec::new();
                loop {
                    symbols.push(self.expect(TokenKind::Identifier)?);

                    let next = self.peek();
                    match next.kind {
                        TokenKind::Comma => {
                            self.advance();
                        }
                        TokenKind::RightBrace => {
                            self.advance();
                            break;
                        }
                        _ => {
                            return Err(FrontendErr::new(
                                next.span,
                                format!(
                                    "Expected \",\" or \"}}\", found \"{}\" instead",
                                    next.kind
                                ),
                            ));
                        }
                    }
                }

                Ok(ImportKind::Symbols(symbols))
            }
            TokenKind::Star => {
                self.advance();
                Ok(ImportKind::All)
            }
            _ => Err(FrontendErr::new(
                peek.span,
                format!(
                    "Expected \";\", \"{{\" or \"*\", found \"{}\" instead",
                    peek.kind
                ),
            )),
        }
    }

    fn stmt_fun(&mut self) -> Result<Box<Statement>> {
        let first = self.peek();

        let is_public = self.consume(TokenKind::Pub);
        let is_extern = self.consume(TokenKind::Extern);
        self.expect(TokenKind::Fun)?;
        let name = self.expect(TokenKind::Identifier)?;

        self.expect(TokenKind::LeftParen)?;
        let mut params = Vec::new();
        if !self.check(TokenKind::RightParen) {
            loop {
                let p_name = self.expect(TokenKind::Identifier)?;
                self.expect(TokenKind::Colon)?;
                let ty = self.expr_ty()?;

                if params.len() == MAX_PARAMS {
                    return Err(FrontendErr::new(
                        name.span,
                        format!("Function cannot have more than {MAX_PARAMS} parameters"),
                    ));
                } else {
                    params.push(Param { name: p_name, ty });
                }

                if !self.consume(TokenKind::Comma) {
                    break;
                }
            }
        }
        self.expect(TokenKind::RightParen)?;

        let mut return_ty = Ty::Void;
        if self.consume(TokenKind::Arrow) {
            return_ty = self.expr_ty()?;
        }

        let (body, span) = if is_extern {
            let semi = self.expect(TokenKind::Semicolon)?;
            (None, first.span.join(semi.span))
        } else {
            let body = self.stmt_block()?;
            let span = first.span.join(body.span);
            (Some(body), span)
        };

        Ok(Box::from(Statement {
            span,
            kind: StatementKind::Fun(FunStmt {
                is_public,
                is_extern,
                name,
                params,
                return_ty,
                body,
            }),
        }))
    }

    fn stmt_var(&mut self) -> Result<Box<Statement>> {
        let keyword = self.expect(TokenKind::Let)?;
        let name = self.expect(TokenKind::Identifier)?;

        let ty = if self.consume(TokenKind::Colon) {
            self.expr_ty()?
        } else {
            Ty::Unknown
        };

        self.expect(TokenKind::Equal)?;
        let init = self.expr()?;
        let semi = self.expect(TokenKind::Semicolon)?;

        Ok(Box::from(Statement {
            span: keyword.span.join(semi.span),
            kind: StatementKind::Var(VarStmt { name, ty, init }),
        }))
    }

    fn stmt_if(&mut self) -> Result<Box<Statement>> {
        let keyword = self.expect(TokenKind::If)?;
        let condition = self.expr()?;
        let then_branch = self.stmt_block()?;

        let else_branch = if self.consume(TokenKind::Else) {
            let branch = if self.check(TokenKind::If) {
                self.stmt_if()?
            } else {
                self.stmt_block()?
            };
            Some(branch)
        } else {
            None
        };

        let end = else_branch.as_ref().map_or(then_branch.span, |b| b.span);
        Ok(Box::from(Statement {
            span: keyword.span.join(end),
            kind: StatementKind::If(IfStmt {
                condition,
                then_branch,
                else_branch,
            }),
        }))
    }

    fn stmt_while(&mut self) -> Result<Box<Statement>> {
        let keyword = self.expect(TokenKind::While)?;
        let condition = self.expr()?;
        let body = self.stmt_block()?;

        Ok(Box::from(Statement {
            span: keyword.span.join(body.span),
            kind: StatementKind::While(WhileStmt { condition, body }),
        }))
    }

    fn stmt_for(&mut self) -> Result<Box<Statement>> {
        let keyword = self.expect(TokenKind::For)?;

        let init = if self.consume(TokenKind::Semicolon) {
            None
        } else if self.check(TokenKind::Let) {
            Some(self.stmt_var()?)
        } else {
            Some(self.stmt_expr()?)
        };

        let condition = if self.check(TokenKind::Semicolon) {
            None
        } else {
            Some(self.expr()?)
        };
        self.expect(TokenKind::Semicolon)?;

        let increment = if self.check(TokenKind::LeftBrace) {
            None
        } else {
            Some(self.expr()?)
        };

        let body = self.stmt_block()?;

        Ok(Box::from(Statement {
            span: keyword.span.join(body.span),
            kind: StatementKind::For(ForStmt {
                init,
                condition,
                increment,
                body,
            }),
        }))
    }

    fn stmt_return(&mut self) -> Result<Box<Statement>> {
        let keyword = self.expect(TokenKind::Return)?;
        let value = if self.check(TokenKind::Semicolon) {
            None
        } else {
            Some(self.expr()?)
        };
        let semi = self.expect(TokenKind::Semicolon)?;

        Ok(Box::from(Statement {
            span: keyword.span.join(semi.span),
            kind: StatementKind::Return(value),
        }))
    }

    fn stmt_block(&mut self) -> Result<Box<Statement>> {
        let left = self.expect(TokenKind::LeftBrace)?;

        let mut stmts = Vec::new();
        while self.has_more() && !self.check(TokenKind::RightBrace) {
            stmts.push(self.stmt_scoped()?);
        }
        let right = self.expect(TokenKind::RightBrace)?;

        Ok(Box::from(Statement {
            span: left.span.join(right.span),
            kind: StatementKind::Block(stmts),
        }))
    }

    fn stmt_break(&mut self) -> Result<Box<Statement>> {
        let keyword = self.expect(TokenKind::Break)?;
        let semi = self.expect(TokenKind::Semicolon)?;
        Ok(Box::from(Statement {
            span: keyword.span.join(semi.span),
            kind: StatementKind::Break,
        }))
    }

    fn stmt_continue(&mut self) -> Result<Box<Statement>> {
        let keyword = self.expect(TokenKind::Continue)?;
        let semi = self.expect(TokenKind::Semicolon)?;
        Ok(Box::from(Statement {
            span: keyword.span.join(semi.span),
            kind: StatementKind::Continue,
        }))
    }

    fn stmt_expr(&mut self) -> Result<Box<Statement>> {
        let expr = self.expr()?;
        let semi = self.expect(TokenKind::Semicolon)?;
        Ok(Box::from(Statement {
            span: expr.span.join(semi.span),
            kind: StatementKind::Expr(expr),
        }))
    }

    fn expr(&mut self) -> Result<Box<Expression>> {
        self.expr_assignment()
    }

    fn expr_assignment(&mut self) -> Result<Box<Expression>> {
        let left = self.expr_or()?;
        if !self.check(TokenKind::Equal) {
            return Ok(left);
        }
        self.advance();

        let ExpressionKind::Var(target) = left.kind else {
            return Err(FrontendErr::new(
                left.span,
                "invalid assignment target".to_string(),
            ));
        };

        let value = self.expr_assignment()?;

        Ok(Box::from(Expression {
            span: left.span.join(value.span),
            kind: ExpressionKind::Assign {
                target,
                value: value,
            },
            ty: Ty::Unknown,
        }))
    }

    fn binary_level(
        &mut self,
        next: fn(&mut Self) -> Result<Box<Expression>>,
        ops: &[TokenKind],
    ) -> Result<Box<Expression>> {
        let mut left = next(self)?;

        while self.check_any(ops) {
            let op = self.advance();
            let right = next(self)?;
            left = Box::from(Expression {
                span: left.span.join(right.span),
                kind: ExpressionKind::Binary { left, op, right },
                ty: Ty::Unknown,
            });
        }
        Ok(left)
    }

    fn expr_or(&mut self) -> Result<Box<Expression>> {
        self.binary_level(Self::expr_and, TokenKind::or())
    }
    fn expr_and(&mut self) -> Result<Box<Expression>> {
        self.binary_level(Self::expr_equality, TokenKind::and())
    }
    fn expr_equality(&mut self) -> Result<Box<Expression>> {
        self.binary_level(Self::expr_comparison, TokenKind::equality())
    }
    fn expr_comparison(&mut self) -> Result<Box<Expression>> {
        self.binary_level(Self::expr_term, TokenKind::comparison())
    }
    fn expr_term(&mut self) -> Result<Box<Expression>> {
        self.binary_level(Self::expr_factor, TokenKind::term())
    }
    fn expr_factor(&mut self) -> Result<Box<Expression>> {
        self.binary_level(Self::expr_unary, TokenKind::factor())
    }

    fn expr_unary(&mut self) -> Result<Box<Expression>> {
        if !self.check_any(TokenKind::unary()) {
            return self.expr_postfix();
        }
        let op = self.advance();
        let right = self.expr_unary()?;

        Ok(Box::from(Expression {
            span: op.span.join(right.span),
            kind: ExpressionKind::Unary { op, right: right },
            ty: Ty::Unknown,
        }))
    }

    fn expr_postfix(&mut self) -> Result<Box<Expression>> {
        let mut left = self.expr_primary()?;
        while self.consume(TokenKind::LeftParen) {
            left = self.finish_call(left)?;
        }
        Ok(left)
    }

    fn finish_call(&mut self, callee: Box<Expression>) -> Result<Box<Expression>> {
        let ExpressionKind::Var(callee_tok) = callee.kind else {
            return Err(FrontendErr::new(
                callee.span,
                "expression is not callable".to_string(),
            ));
        };

        let mut args = Vec::new();
        if !self.check(TokenKind::RightParen) {
            loop {
                args.push(self.expr()?);
                if !self.consume(TokenKind::Comma) {
                    break;
                }
            }
        }
        let right_paren = self.expect(TokenKind::RightParen)?;

        Ok(Box::from(Expression {
            span: callee.span.join(right_paren.span),
            kind: ExpressionKind::Call {
                callee: callee_tok,
                args,
            },
            ty: Ty::Unknown,
        }))
    }

    fn expr_primary(&mut self) -> Result<Box<Expression>> {
        if !self.has_more() {
            return Err(FrontendErr::new(
                self.peek().span,
                "expected expression, found EOF".to_string(),
            ));
        }

        let next = self.advance();
        let lexeme = next.lexeme();
        match next.kind {
            TokenKind::Identifier => Ok(Box::from(Expression {
                span: next.span,
                kind: ExpressionKind::Var(next),
                ty: Ty::Unknown,
            })),

            TokenKind::Integer => {
                let value = lexeme.parse::<u64>().map_err(|_| {
                    FrontendErr::new(next.span, "Invalid integer literal".to_string())
                })?;
                Ok(Box::from(Expression {
                    span: next.span,
                    kind: ExpressionKind::Primary(Literal::Integer(value)),
                    ty: Ty::Unknown,
                }))
            }
            TokenKind::Float => {
                let value = lexeme.parse::<f64>().map_err(|_| {
                    FrontendErr::new(next.span, "Invalid float literal".to_string())
                })?;
                Ok(Box::from(Expression {
                    span: next.span,
                    kind: ExpressionKind::Primary(Literal::Float(value)),
                    ty: Ty::Unknown,
                }))
            }
            TokenKind::String => {
                let inner = lexeme[1..lexeme.len() - 1].to_string();
                Ok(Box::from(Expression {
                    span: next.span,
                    kind: ExpressionKind::Primary(Literal::Str(inner)),
                    ty: Ty::Unknown,
                }))
            }
            TokenKind::Char => {
                let inner = &lexeme[1..lexeme.len() - 1];
                let c = inner.chars().next().ok_or(FrontendErr::new(
                    next.span,
                    "Invalid char literal".to_string(),
                ))?;
                Ok(Box::from(Expression {
                    span: next.span,
                    kind: ExpressionKind::Primary(Literal::Char(c)),
                    ty: Ty::Unknown,
                }))
            }
            TokenKind::True => Ok(Box::from(Expression {
                span: next.span,
                kind: ExpressionKind::Primary(Literal::Bool(true)),
                ty: Ty::Unknown,
            })),
            TokenKind::False => Ok(Box::from(Expression {
                span: next.span,
                kind: ExpressionKind::Primary(Literal::Bool(false)),
                ty: Ty::Unknown,
            })),

            TokenKind::LeftParen => {
                let mut inner = self.expr()?;
                let right_paren = self.expect(TokenKind::RightParen)?;
                inner.span = next.span.join(right_paren.span);
                Ok(inner)
            }

            _ => Err(FrontendErr::new(
                next.span,
                format!("expected expression, found '{}' instead", next.kind),
            )),
        }
    }

    fn expr_ty(&mut self) -> Result<Ty> {
        if !self.has_more() {
            return Err(FrontendErr::new(
                self.peek().span,
                "expected type, found EOF".to_string(),
            ));
        }

        let next = self.advance();
        let lexeme = next.lexeme();

        match lexeme {
            "string" => Ok(Ty::String),
            "int" => Ok(Ty::Integer),
            "float" => Ok(Ty::Float),
            "char" => Ok(Ty::Char),
            "bool" => Ok(Ty::Bool),
            "void" => Ok(Ty::Void),
            _ => Err(FrontendErr::new(
                next.span,
                format!("unknown type '{}'", lexeme),
            )),
        }
    }

    fn has_more(&self) -> bool {
        self.current < self.tokens.len() && self.peek().kind != TokenKind::Eof
    }

    fn peek(&self) -> Token {
        self.tokens[self.current.min(self.tokens.len() - 1)]
    }

    fn advance(&mut self) -> Token {
        let current = self.peek();
        self.current += 1;
        current
    }

    fn check(&mut self, kind: TokenKind) -> bool {
        self.peek().kind == kind
    }

    fn check_any(&mut self, kinds: &[TokenKind]) -> bool {
        kinds.contains(&self.peek().kind)
    }

    fn consume(&mut self, kind: TokenKind) -> bool {
        if self.check(kind) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, kind: TokenKind) -> Result<Token> {
        let token = self.advance();
        if token.kind != kind {
            return Err(FrontendErr::new(
                token.span,
                format!("Expected {}, received {} instead", kind, token.kind),
            ));
        }
        Ok(token)
    }
}
