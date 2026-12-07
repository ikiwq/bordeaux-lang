use std::fmt::{self};

#[derive(Copy, Clone, Eq, PartialEq)]
pub enum Ty {
    String,
    Integer,
    Float,
    Char,
    Bool,
    Void,
    Unknown,
}

impl Ty {
    pub fn is_numerical(self) -> bool {
        self == Ty::Integer || self == Ty::Float
    }

    pub fn is_comparable(self) -> bool {
        self == Ty::Integer || self == Ty::Float
    }

    pub fn is_equal_comparable(self) -> bool {
        self.is_comparable() || self == Ty::String || self == Ty::Char || self == Ty::Bool
    }

    pub fn c_type(self) -> &'static str {
        match self {
            Ty::String => "str_t",
            Ty::Integer => "int",
            Ty::Float => "float",
            Ty::Char => "char",
            Ty::Bool => "bool",
            Ty::Void => "void",
            Ty::Unknown => "unknown",
        }
    }
}

impl fmt::Display for Ty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Ty::String => "string",
            Ty::Integer => "int",
            Ty::Float => "float",
            Ty::Char => "char",
            Ty::Bool => "bool",
            Ty::Void => "void",
            Ty::Unknown => "unknown",
        };
        f.write_str(s)
    }
}
