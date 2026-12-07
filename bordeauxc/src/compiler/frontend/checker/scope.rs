use std::collections::HashMap;

use crate::compiler::frontend::{ast::ty::Ty, checker::obj::Obj};

#[derive(Eq, PartialEq)]
pub enum ScopeKind {
    Global,
    Fun,
    Block,
    Loop,
}

pub struct Scope {
    pub kind: ScopeKind,
    pub objs: HashMap<&'static str, Obj>,
    pub return_ty: Option<Ty>,
}

impl Scope {
    pub fn global() -> Self {
        Scope {
            kind: ScopeKind::Global,
            objs: HashMap::new(),
            return_ty: None,
        }
    }
}
