use std::{fmt::{self, Error, Formatter}};

use crate::span::Span;

#[derive(PartialEq, Debug)]
pub struct Expr{
    kind: ExprKind,
    span: Span
}

impl Expr{
    pub fn new(kind: ExprKind, span: Span) -> Self {
        Self { kind, span }
    }

    pub fn kind(&self) -> &ExprKind{
        &self.kind
    }

    pub fn span(&self) -> Span{
        self.span
    }
}

impl fmt::Display for Expr{
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error>{
        match self.kind{
            ExprKind::FloatLiteral(float) => write!(f, "{:?}", float),
            ExprKind::IntLiteral(int) => write!(f, "{}", int),
            ExprKind::BoolLiteral(b) => write!(f, "{}", b),
            ExprKind::Unary { op, ref operand } => {
                write!(f, "{}(", op)?;
                operand.fmt(f)?;
                write!(f, ")")
            },
            ExprKind::Binary { op, ref l, ref r } => {
                write!(f, "{}(", op)?;
                l.fmt(f)?;
                write!(f, ",")?;
                r.fmt(f)?;
                write!(f, ")")
            },
        }
    }
}

#[derive(PartialEq, Debug)]
pub enum ExprKind {
    FloatLiteral(f64), IntLiteral(i64), BoolLiteral(bool),
    Unary{
        op: UnaryOp,
        operand: Box<Expr>,
    },

    Binary{
        op: BinaryOperator,
        l: Box<Expr>,
        r: Box<Expr>
    }
}

impl Expr {
    pub fn from_unary(op: UnaryOp, operand: Expr, span: Span) -> Self {
        Expr{
            kind: ExprKind::Unary {
                op, operand:
                Box::new(operand)
            },
            span
        }
    }

    pub fn from_binary(l: Expr, op: BinaryOperator, r: Expr, span: Span) -> Self {
        Expr{
            kind: ExprKind::Binary {
                l: Box::new(l),
                op,
                r: Box::new(r)
            },
            span
        }
    }

    pub fn from_int_literal(n: i64, span: Span) -> Self{
        Expr{
            kind: ExprKind::IntLiteral(n),
            span
        }
    }

    pub fn from_float_literal(n: f64, span: Span) -> Self{
        Expr{
            kind: ExprKind::FloatLiteral(n),
            span
        }
    }

    pub fn from_bool_literal(b: bool, span: Span)-> Self{
        Expr{
            kind: ExprKind::BoolLiteral(b),
            span
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum UnaryOp{
    Plus,
    Minus,
    Not
}
impl UnaryOp {
    pub const fn prefix_power(self) ->u8{
        5
    }
}

impl fmt::Display for UnaryOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UnaryOp::Plus => write!(f, "Pos"),
            UnaryOp::Minus => write!(f, "Neg"),
            UnaryOp::Not => write!(f, "Not"),
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum BinaryOperator {
    Add,
    Sub,
    Mul,
    Div,

    Equals,
    Greater,
    Less,
    GreaterEq,
    LessEq,
    NotEq
}

impl BinaryOperator{
    pub const fn left_power(self) -> u8{
        match self{
            BinaryOperator::Add | BinaryOperator::Sub => 1,
            BinaryOperator::Mul | BinaryOperator::Div => 3,
            BinaryOperator::Equals => todo!(),
            BinaryOperator::Greater => todo!(),
            BinaryOperator::Less => todo!(),
            BinaryOperator::GreaterEq => todo!(),
            BinaryOperator::LessEq => todo!(),
            BinaryOperator::NotEq => todo!(),
        }
    }

    pub const fn right_power(self) -> u8{
        match self{
            BinaryOperator::Add | BinaryOperator::Sub => 2,
            BinaryOperator::Mul | BinaryOperator::Div => 4,
            BinaryOperator::Equals => todo!(),
            BinaryOperator::Greater => todo!(),
            BinaryOperator::Less => todo!(),
            BinaryOperator::GreaterEq => todo!(),
            BinaryOperator::LessEq => todo!(),
            BinaryOperator::NotEq => todo!(),
        }
    }
}

impl fmt::Display for BinaryOperator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BinaryOperator::Add => write!(f, "Add"),
            BinaryOperator::Sub => write!(f, "Sub"),
            BinaryOperator::Div => write!(f, "Div"),
            BinaryOperator::Mul => write!(f, "Mul"),
            BinaryOperator::Equals => write!(f, "Equals"),
            BinaryOperator::Greater => write!(f, "Greater"),
            BinaryOperator::Less => write!(f, "Less"),
            BinaryOperator::GreaterEq => write!(f, "GreaterEq"),
            BinaryOperator::LessEq => write!(f, "LessEq"),
            BinaryOperator::NotEq => write!(f, "NotEq"),
        }
    }
}