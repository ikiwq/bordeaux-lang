use std::fmt;

use crate::compiler::frontend::{
    ast::{expression::Expression, ty::Ty},
    scanner::{span::Span, token::Token},
};

#[derive(Clone, Copy)]
pub struct Param {
    pub name: Token,
    pub ty: Ty,
}

pub struct ImportStmt {
    pub path: Vec<Token>,
    pub kind: ImportKind,
}

pub enum ImportKind {
    Qualified,
    Symbols(Vec<Token>),
    All,
}

impl fmt::Display for ImportStmt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, subpath) in self.path.iter().enumerate() {
            write!(f, "{}", subpath.lexeme())?;
            if i < self.path.len() - 1 {
                write!(f, ".")?;
            }
        }

        match &self.kind {
            ImportKind::Symbols(symbols) => {
                write!(f, " (")?;
                for (i, token) in symbols.iter().enumerate() {
                    write!(f, "{}", token.lexeme())?;
                    if i < symbols.len() - 1 {
                        write!(f, ", ")?;
                    }
                }
                write!(f, ")")?;
            }
            ImportKind::All => write!(f, ".*")?,
            _ => {}
        };

        Ok(())
    }
}

pub struct FunStmt {
    pub is_public: bool,
    pub is_extern: bool,
    pub name: Token,
    pub params: Vec<Param>,
    pub return_ty: Ty,
    pub body: Option<Box<Statement>>,
}

pub struct VarStmt {
    pub name: Token,
    pub ty: Ty,
    pub init: Box<Expression>,
}

pub struct IfStmt {
    pub condition: Box<Expression>,
    pub then_branch: Box<Statement>,
    pub else_branch: Option<Box<Statement>>,
}

pub struct ForStmt {
    pub init: Option<Box<Statement>>,
    pub condition: Option<Box<Expression>>,
    pub increment: Option<Box<Expression>>,
    pub body: Box<Statement>,
}

pub struct WhileStmt {
    pub condition: Box<Expression>,
    pub body: Box<Statement>,
}

pub enum StatementKind {
    Import(ImportStmt),
    Fun(FunStmt),
    Var(VarStmt),
    If(IfStmt),
    For(ForStmt),
    While(WhileStmt),
    Return(Option<Box<Expression>>),
    Block(Vec<Box<Statement>>),
    Continue,
    Break,
    Expr(Box<Expression>),
}

pub struct Statement {
    pub span: Span,
    pub kind: StatementKind,
}

impl Statement {
    fn fmt_tree(&self, f: &mut fmt::Formatter<'_>, level: usize) -> fmt::Result {
        let pad = "  ".repeat(level);

        match &self.kind {
            StatementKind::Import(import) => {
                writeln!(f, "{pad}Import {import}")
            }
            StatementKind::Fun(fun) => {
                writeln!(
                    f,
                    "{pad}Fun {} (public: {}, extern: {}) -> {}",
                    fun.name.lexeme(),
                    fun.is_public,
                    fun.is_extern,
                    fun.return_ty
                )?;
                for p in &fun.params {
                    writeln!(f, "{pad}  Param {}: {}", p.name.lexeme(), p.ty)?;
                }
                if let Some(body) = &fun.body {
                    writeln!(f, "{pad}  Body")?;
                    body.fmt_tree(f, level + 2)?;
                }
                Ok(())
            }
            StatementKind::Var(var) => {
                writeln!(f, "{pad}Var {}: {}", var.name.lexeme(), var.ty)?;
                writeln!(f, "{pad}  Init {}", var.init)
            }
            StatementKind::If(s) => {
                writeln!(f, "{pad}If")?;
                writeln!(f, "{pad}  Condition {}", s.condition)?;
                writeln!(f, "{pad}  Then")?;
                s.then_branch.fmt_tree(f, level + 2)?;
                if let Some(e) = &s.else_branch {
                    writeln!(f, "{pad}  Else")?;
                    e.fmt_tree(f, level + 2)?;
                }
                Ok(())
            }
            StatementKind::For(s) => {
                writeln!(f, "{pad}For")?;
                if let Some(init) = &s.init {
                    writeln!(f, "{pad}  Init")?;
                    init.fmt_tree(f, level + 2)?;
                }
                if let Some(c) = &s.condition {
                    writeln!(f, "{pad}  Condition {c}")?;
                }
                if let Some(i) = &s.increment {
                    writeln!(f, "{pad}  Increment {i}")?;
                }
                writeln!(f, "{pad}  Body")?;
                s.body.fmt_tree(f, level + 2)
            }
            StatementKind::While(s) => {
                writeln!(f, "{pad}While")?;
                writeln!(f, "{pad}  Condition {}", s.condition)?;
                writeln!(f, "{pad}  Body")?;
                s.body.fmt_tree(f, level + 2)
            }
            StatementKind::Return(expr) => match expr {
                Some(e) => writeln!(f, "{pad}Return {e}"),
                None => writeln!(f, "{pad}Return"),
            },
            StatementKind::Block(stmts) => {
                writeln!(f, "{pad}Block")?;
                for s in stmts {
                    s.fmt_tree(f, level + 1)?;
                }
                Ok(())
            }
            StatementKind::Continue => writeln!(f, "{pad}Continue"),
            StatementKind::Break => writeln!(f, "{pad}Break"),
            StatementKind::Expr(e) => writeln!(f, "{pad}Expr {e}"),
        }
    }
}

impl fmt::Display for Statement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.fmt_tree(f, 0)
    }
}
