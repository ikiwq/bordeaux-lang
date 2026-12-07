use std::collections::HashMap;

use crate::compiler::frontend::{
    ast::{
        expression::{Expression, ExpressionKind, Literal},
        statement::{FunStmt, Statement, StatementKind},
        ty::Ty::{self},
    },
    checker::{
        obj::Obj,
        scope::{Scope, ScopeKind},
    },
    err::FrontendErr,
    scanner::token::{Token, TokenKind},
};

mod obj;
mod scope;

pub struct Checker {
    scopes: Vec<Scope>,
}

type Result<T> = std::result::Result<T, FrontendErr>;

impl Checker {
    fn new() -> Self {
        let mut scopes = Vec::new();
        scopes.push(Scope::global());
        Checker { scopes }
    }

    pub fn check(statements: &mut Vec<Box<Statement>>) -> Vec<FrontendErr> {
        let mut checker = Checker::new();
        let mut errors = Vec::new();

        for statement in statements.iter() {
            if let StatementKind::Fun(fun) = &statement.kind {
                if let Err(err) = checker.declare_fun(fun) {
                    errors.push(err);
                }
            }
        }

        for statement in statements {
            if let Err(err) = checker.check_statement(statement) {
                errors.push(err);
            }
        }

        return errors;
    }

    fn check_statement(&mut self, statement: &mut Box<Statement>) -> Result<()> {
        match &mut statement.kind {
            StatementKind::Fun(fun) => {
                self.push_fun_scope(fun.return_ty);

                for param in &fun.params {
                    if let Err(err) = self.declare_var(param.name, param.ty) {
                        return Err(err);
                    }
                }

                if let Some(body) = &mut fun.body {
                    self.check_statement(body)?;
                }

                self.pop_scope();
                Ok(())
            }
            StatementKind::Var(var) => {
                let actual_ty = self.check_expr(&mut var.init)?;

                if var.ty == Ty::Unknown {
                    var.ty = actual_ty;
                } else if var.ty != actual_ty {
                    return Err(FrontendErr::new(
                        var.name.span,
                        format!("Expected {}, received {}", var.ty, actual_ty),
                    ));
                }

                self.declare_var(var.name, var.ty)?;
                Ok(())
            }
            StatementKind::If(if_stmt) => {
                let condition_ty = self.check_expr(&mut if_stmt.condition)?;
                if condition_ty != Ty::Bool {
                    return Err(FrontendErr::new(
                        if_stmt.condition.span,
                        "If condition must be a boolean expression".to_string(),
                    ));
                }

                self.check_statement(&mut if_stmt.then_branch)?;

                if let Some(else_branch) = &mut if_stmt.else_branch {
                    self.check_statement(else_branch)?;
                }

                Ok(())
            }
            StatementKind::For(for_stmt) => {
                self.push_scope(ScopeKind::Loop);

                if let Some(initializer) = &mut for_stmt.init {
                    self.check_statement(initializer)?;
                }

                if let Some(condition) = &mut for_stmt.condition {
                    let condition_ty = self.check_expr(condition)?;
                    if condition_ty != Ty::Bool {
                        return Err(FrontendErr::new(
                            condition.span,
                            "For condition must be a boolean expression".to_string(),
                        ));
                    }
                }

                if let Some(increment) = &mut for_stmt.increment {
                    self.check_expr(increment)?;
                }

                self.check_statement(&mut for_stmt.body)?;

                self.pop_scope();
                Ok(())
            }
            StatementKind::While(while_stmt) => {
                let condition_ty = self.check_expr(&mut while_stmt.condition)?;
                if condition_ty != Ty::Bool {
                    return Err(FrontendErr::new(
                        while_stmt.condition.span,
                        "While condition must be a boolean expression".to_string(),
                    ));
                }

                self.check_statement(&mut while_stmt.body)?;

                Ok(())
            }
            StatementKind::Return(value) => {
                let return_ty = match value {
                    Some(expr) => self.check_expr(expr)?,
                    None => Ty::Void,
                };

                let fun_scope = self.get_fun_scope().ok_or(FrontendErr::new(
                    statement.span,
                    "Cannot use \"return\" keyword outside of function".to_string(),
                ))?;

                let expected_ty = fun_scope.return_ty.unwrap_or(Ty::Void);
                if return_ty != expected_ty {
                    return Err(FrontendErr::new(
                        statement.span,
                        format!(
                            "Mismatched return type: expected {} but received {} instead",
                            expected_ty, return_ty
                        ),
                    ));
                }

                Ok(())
            }
            StatementKind::Block(stmts) => {
                self.push_scope(ScopeKind::Block);
                for statement in stmts {
                    self.check_statement(statement)?;
                }
                self.pop_scope();
                Ok(())
            }
            StatementKind::Continue => {
                if !self.in_loop() {
                    return Err(FrontendErr::new(
                        statement.span,
                        format!("Cannot use \"continue\" keyword outside of loop statement"),
                    ));
                }
                Ok(())
            }
            StatementKind::Break => {
                if !self.in_loop() {
                    return Err(FrontendErr::new(
                        statement.span,
                        format!("Cannot use \"break\" keyword outside of loop statement"),
                    ));
                }
                Ok(())
            }
            StatementKind::Expr(expr) => {
                self.check_expr(expr)?;
                Ok(())
            }
            _ => Err(FrontendErr::new(
                statement.span,
                "Unknown statement".to_string(),
            )),
        }
    }

    fn check_expr(&self, expr: &mut Box<Expression>) -> Result<Ty> {
        let ty = match &mut expr.kind {
            ExpressionKind::Binary { left, op, right } => self.check_binary(left, *op, right),
            ExpressionKind::Unary { op, right } => self.check_unary(*op, right),
            ExpressionKind::Call { callee, args } => self.check_call(*callee, args),
            ExpressionKind::Var(identifier) => self.check_var(*identifier),
            ExpressionKind::Assign { target, value } => self.check_assign(*target, value),
            ExpressionKind::Primary(literal) => {
                let ty = match literal {
                    Literal::Str(_) => Ty::String,
                    Literal::Float(_) => Ty::Float,
                    Literal::Integer(_) => Ty::Integer,
                    Literal::Char(_) => Ty::Char,
                    Literal::Bool(_) => Ty::Bool,
                };
                Ok(ty)
            }
        }?;
        expr.ty = ty;
        Ok(ty)
    }

    fn check_binary(
        &self,
        left: &mut Box<Expression>,
        op: Token,
        right: &mut Box<Expression>,
    ) -> Result<Ty> {
        let span = left.span.join(right.span);

        let left_ty = self.check_expr(left)?;
        let right_ty = self.check_expr(right)?;

        if left_ty != right_ty {
            return Err(FrontendErr::new(
                span,
                format!("Mismatched operands types {} and {}", left_ty, right_ty),
            ));
        }

        match op.kind {
            TokenKind::And | TokenKind::Or => {
                if left_ty != Ty::Bool {
                    return Err(FrontendErr::new(
                        span,
                        "Logical operators require boolean operands".to_string(),
                    ));
                }
                Ok(Ty::Bool)
            }
            TokenKind::Star | TokenKind::Slash | TokenKind::Percent | TokenKind::Minus => {
                if !left_ty.is_numerical() {
                    return Err(FrontendErr::new(
                        span,
                        format!("Type {} cannot be computed", left_ty),
                    ));
                }
                Ok(left_ty)
            }
            TokenKind::Plus => {
                if !left_ty.is_numerical() && left_ty != Ty::String {
                    return Err(FrontendErr::new(
                        span,
                        format!("Type {} cannot be added", left_ty),
                    ));
                }
                Ok(left_ty)
            }
            TokenKind::Greater
            | TokenKind::GreaterEqual
            | TokenKind::Less
            | TokenKind::LessEqual => {
                if !left.ty.is_comparable() {
                    return Err(FrontendErr::new(
                        span,
                        format!("Type {} cannot be compared", left_ty),
                    ));
                }
                Ok(Ty::Bool)
            }
            TokenKind::EqualEqual | TokenKind::BangEqual => {
                if !left.ty.is_equal_comparable() {
                    return Err(FrontendErr::new(
                        span,
                        format!("Type {} cannot be compared", left_ty),
                    ));
                }
                Ok(Ty::Bool)
            }
            _ => Err(FrontendErr::new(
                span,
                "Unrecognized binary expression".to_string(),
            )),
        }
    }

    fn check_unary(&self, op: Token, right: &mut Box<Expression>) -> Result<Ty> {
        let span = op.span.join(right.span);

        let ty = self.check_expr(right)?;
        right.ty = ty;

        if op.kind == TokenKind::Bang && ty != Ty::Bool {
            return Err(FrontendErr::new(
                span,
                "Bang (!) operator is applicable only to boolean expressions".to_string(),
            ));
        }
        if op.kind == TokenKind::Minus && !ty.is_numerical() {
            return Err(FrontendErr::new(
                span,
                "Minus (-) operator is applicable only to numerical expressions".to_string(),
            ));
        }

        return Ok(ty);
    }

    fn check_call(&self, callee: Token, args: &mut Vec<Box<Expression>>) -> Result<Ty> {
        match self.get_obj(callee.lexeme()) {
            Some(Obj::Fun(fun)) => {
                if fun.params.len() != args.len() {
                    return Err(FrontendErr::new(
                        callee.span,
                        format!(
                            "Function requires {} params, but received {} arguments",
                            fun.params.len(),
                            args.len()
                        ),
                    ));
                }

                for (i, param) in fun.params.iter().enumerate() {
                    let arg_ty = self.check_expr(args.get_mut(i).unwrap())?;
                    let arg = args.get(i).unwrap();

                    if param.ty != arg_ty {
                        return Err(FrontendErr::new(
                            arg.span,
                            format!("Expexted {}, received {} instead", param.ty, arg.ty),
                        ));
                    }
                }

                return Ok(fun.return_ty);
            }
            _ => Err(FrontendErr::new(
                callee.span,
                "Expression is not callable".to_string(),
            )),
        }
    }

    fn check_var(&self, identifier: Token) -> Result<Ty> {
        match self.get_obj(identifier.lexeme()) {
            Some(Obj::Var(var)) => Ok(var.ty),
            _ => Err(FrontendErr::new(
                identifier.span,
                "Expression is not a variable".to_string(),
            )),
        }
    }

    fn check_assign(&self, target: Token, value: &mut Box<Expression>) -> Result<Ty> {
        let value_ty = self.check_expr(value)?;
        match self.get_obj(target.lexeme()) {
            Some(Obj::Var(var)) => {
                if var.ty != value_ty {
                    return Err(FrontendErr::new(
                        target.span,
                        format!("Expected {}, received {}", var.ty, value_ty),
                    ));
                }
                Ok(value_ty)
            }
            _ => Err(FrontendErr::new(
                target.span,
                "Unassignable expression".to_string(),
            )),
        }
    }

    fn get_obj(&self, lexeme: &'static str) -> Option<&Obj> {
        for scope in self.scopes.iter().rev() {
            if let Some(obj) = scope.objs.get(lexeme) {
                return Some(obj);
            }
        }

        None
    }

    fn declare_fun(&mut self, fun: &FunStmt) -> Result<()> {
        let last_scope = self.scopes.last_mut().unwrap();
        if last_scope.objs.contains_key(fun.name.lexeme()) {
            return Err(FrontendErr::new(
                fun.name.span,
                format!("Cannot redefine symbol {}", fun.name.lexeme()),
            ));
        }

        self.scopes.last_mut().unwrap().objs.insert(
            fun.name.lexeme(),
            Obj::Fun(obj::FunObj {
                is_public: fun.is_public,
                identifier: fun.name,
                params: fun.params.clone(),
                return_ty: fun.return_ty,
            }),
        );

        Ok(())
    }

    fn in_loop(&self) -> bool {
        for scope in self.scopes.iter().rev() {
            match scope.kind {
                ScopeKind::Loop => return true,
                ScopeKind::Global | ScopeKind::Fun => return false,
                _ => {}
            }
        }
        false
    }

    fn push_scope(&mut self, kind: ScopeKind) {
        self.scopes.push(Scope {
            kind,
            objs: HashMap::new(),
            return_ty: None,
        });
    }

    fn push_fun_scope(&mut self, return_ty: Ty) {
        self.scopes.push(Scope {
            kind: ScopeKind::Fun,
            objs: HashMap::new(),
            return_ty: Some(return_ty),
        });
    }

    fn get_fun_scope(&self) -> Option<&Scope> {
        for scope in self.scopes.iter().rev() {
            if scope.kind == ScopeKind::Fun {
                return Some(scope);
            }
        }
        None
    }

    fn declare_var(&mut self, name: Token, ty: Ty) -> Result<()> {
        let last_scope = self.scopes.last_mut().unwrap();
        if last_scope.objs.contains_key(name.lexeme()) {
            return Err(FrontendErr::new(
                name.span,
                format!("Cannot redefine symbol {}", name.lexeme()),
            ));
        }
        last_scope.objs.insert(
            name.lexeme(),
            Obj::Var(obj::VarObj {
                identifier: name,
                ty,
            }),
        );
        Ok(())
    }

    fn pop_scope(&mut self) {
        self.scopes.pop();
    }
}
