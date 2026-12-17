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
                OpCode::Add => write!(f, "ADD"),
                OpCode::Sub => write!(f, "SUB"),
                OpCode::Mul => write!(f, "MUL"),
                OpCode::Div => write!(f, "DIV"),
                OpCode::Neg => write!(f, "NEG"),
                OpCode::Not => write!(f, "NOT"),
                OpCode::Or => write!(f, "OR"),
                OpCode::And => write!(f, "AND"),
                OpCode::Xor => write!(f, "XOR"),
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
    Add,
    Sub,
    Mul,
    Div,
    Neg,
    
    Not,
    Or,
    And,
    Xor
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
