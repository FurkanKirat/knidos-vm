use std::fmt::{self, Formatter};

use crate::span::Span;

pub struct Chunk{
    ops: Vec<OpCode>,
    vals: Vec<Value>,
    spans: Vec<Span>
}

impl Chunk{
    pub fn new() ->Self{
        Self { ops: vec![], vals: vec![], spans: vec![] }
    }

    pub fn emit_constant(&mut self, val: Value, span: Span){
        self.vals.push(val);
        let index = self.vals.len() - 1;
        self.add_op(OpCode::Const(index), span);
    }

    pub fn add_op(&mut self, op: OpCode, span: Span){
        self.ops.push(op);
        self.spans.push(span);
    }

    pub fn get_op(&self, index: usize)->Option<&OpCode>{
        self.ops.get(index)
    }

    pub fn get_val(&self, index: usize)->Value{
        self.vals[index]
    }

    pub fn get_span(&self, index: usize)->Span{
        self.spans[index]
    }
}

impl fmt::Display for Chunk{
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let len = self.ops.len();
        for (idx, op,) in self.ops.iter().enumerate(){
            match op{
                OpCode::Const(index) => write!(f, "CONST({})", self.vals[*index]),
                OpCode::ArithmeticOp(a) =>{
                    match a {
                        ArithmeticOp::Add => write!(f, "ADD"),
                        ArithmeticOp::Sub => write!(f, "SUB"),
                        ArithmeticOp::Mul => write!(f, "MUL"),
                        ArithmeticOp::Div => write!(f, "DIV"),
                    }
                },
                OpCode::LogicalOp(l) =>{
                    match l{
                        LogicalOp::Or => write!(f, "OR"),
                        LogicalOp::And => write!(f, "AND"),
                        LogicalOp::Xor => write!(f, "XOR"),
                    }
                }
                OpCode::ComparisonOp(c) =>{
                    match c{
                        ComparisonOp::Less => write!(f, "LESS"),
                        ComparisonOp::LessEq => write!(f, "LEQ"),
                        ComparisonOp::Greater => write!(f, "GREATER"),
                        ComparisonOp::GreaterEq => write!(f, "GEQ"),
                    }
                }
                OpCode::EqualityOp(e) =>{
                    match e {
                        EqualityOp::Equals => write!(f, "EQ"),
                        EqualityOp::NotEq => write!(f, "NEQ"),
                    }
                }
                OpCode::Not => write!(f, "NOT"),
                OpCode::Neg => write!(f, "NEG"),
            }?;
            if idx < len - 1{
                write!(f, "; ")?;
            }
            else{
                write!(f, ";")?;
            }
            
        };
        Ok(())
    }
}

#[derive(PartialEq, Debug, Copy, Clone)]
pub enum OpCode{
    Const(usize), //will use index
    ArithmeticOp(ArithmeticOp),
    LogicalOp(LogicalOp),
    ComparisonOp(ComparisonOp),
    EqualityOp(EqualityOp),
    Not,
    Neg
}

#[derive(PartialEq, Debug, Copy, Clone)]
pub enum ArithmeticOp{
    Add,
    Sub,
    Mul,
    Div
}

#[derive(PartialEq, Debug, Copy, Clone)]
pub enum LogicalOp{
    Or,
    And,
    Xor
}

#[derive(PartialEq, Debug, Copy, Clone)]
pub enum ComparisonOp{
    Less,
    LessEq,
    Greater,
    GreaterEq
}

#[derive(PartialEq, Debug, Copy, Clone)]
pub enum EqualityOp{
    Equals,
    NotEq,
}


#[derive(PartialEq, Debug, Clone, Copy)]
pub enum Value{
    Int(i64),
    Float(f64),
    Bool(bool)
}


impl fmt::Display for Value{
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self{
            Self::Float(float) => {write!(f, "{:?}", float)},
            Self::Int(int) => {write!(f, "{}", int)}
            Self::Bool(b) => write!(f, "{}", b),
        }
    }
}
