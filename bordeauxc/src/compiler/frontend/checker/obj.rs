use crate::compiler::frontend::{
    ast::{statement::Param, ty::Ty},
    scanner::token::Token,
};

pub struct VarObj {
    pub identifier: Token,
    pub ty: Ty,
}

pub struct FunObj {
    pub is_public: bool,
    pub identifier: Token,
    pub params: Vec<Param>,
    pub return_ty: Ty,
}

pub enum Obj {
    Fun(FunObj),
    Var(VarObj),
}
