use std::fmt::{self};

use crate::compiler::frontend::{
    ast::ty::Ty,
    scanner::{span::Span, token::Token},
};

pub enum Literal {
    Str(String),
    Integer(u64),
    Float(f64),
    Char(char),
    Bool(bool),
}

impl Literal {
    pub fn c_value(&self) -> String {
        match self {
            Literal::Str(s) => format!("STR_LIT(\"{}\")", s),
            Literal::Integer(v) => v.to_string(),
            Literal::Float(v) => v.to_string(),
            Literal::Char(c) => format!("'{}'", c),
            Literal::Bool(b) => {
                if *b {
                    "true".into()
                } else {
                    "false".into()
                }
            }
        }
    }
}

impl fmt::Display for Literal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Literal::Str(s) => write!(f, "{s:?}"),
            Literal::Integer(n) => write!(f, "{n}"),
            Literal::Float(x) => write!(f, "{x:?}"),
            Literal::Char(c) => write!(f, "{c:?}"),
            Literal::Bool(b) => write!(f, "{b}"),
        }
    }
}

pub struct Expression {
    pub span: Span,
    pub kind: ExpressionKind,
    pub ty: Ty,
}

pub enum ExpressionKind {
    Primary(Literal),
    Var(Token),
    Unary {
        op: Token,
        right: Box<Expression>,
    },
    Binary {
        left: Box<Expression>,
        op: Token,
        right: Box<Expression>,
    },
    Assign {
        target: Token,
        value: Box<Expression>,
    },
    Call {
        callee: Token,
        args: Vec<Box<Expression>>,
    },
}

impl fmt::Display for Expression {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kind {
            ExpressionKind::Primary(lit) => {
                write!(f, "{}", lit)
            }
            ExpressionKind::Var(token) => {
                write!(f, "{}", token.lexeme())
            }
            ExpressionKind::Unary { op, right } => write!(f, "({}{})", op.lexeme(), right),
            ExpressionKind::Binary { left, op, right } => {
                write!(f, "({} {} {})", left, op.lexeme(), right)
            }
            ExpressionKind::Assign { target, value } => {
                write!(f, "{} = {}", target.lexeme(), value)
            }
            ExpressionKind::Call { callee, args } => {
                write!(f, "{}(", callee.lexeme())?;
                for (i, arg) in args.iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{arg}")?;
                }
                f.write_str(")")
            }
        }
    }
}
