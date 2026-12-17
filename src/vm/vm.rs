use crate::{compiler::chunk::{Chunk, OpCode, Value}, error::RuntimeError, span::Span};

struct Vm{
    stack: Vec<Value>,
    index: usize,
    chunk: Chunk
}

pub fn execute(chunk: Chunk)-> Result<Value, RuntimeError>{
    let mut vm = Vm {stack: vec![], index: 0, chunk};
    vm.execute()
}
impl Vm{
    fn execute(&mut self) -> Result<Value, RuntimeError>{

        loop {
            let op = self.chunk.get_op(self.index).copied();
            
            let Some(op) = op else{
                break;
            };

            let span = self.chunk.get_span(self.index);

            match op{
                OpCode::Const(idx) =>{
                    let val = self.chunk.get_val(idx);
                    self.stack.push(val)
                    
                },
                OpCode::Add | OpCode::Sub | OpCode::Mul | OpCode::Div => {
                    let (second, last) = self.get_last_2();
                    let val = operate_binary(
                        second, 
                        last, 
                        op,
                        span
                    );
                    self.stack.push(val?);
                },
                OpCode::Neg => {
                    let last = self.get_last();
                    let val = operate_unary(last, span)?;
                    self.stack.push(val);
                },
                OpCode::Not => todo!(),
            }

            self.index += 1;
        }
        let last = self.get_last();
        debug_assert!(self.stack.is_empty());
        return Ok(last);
    }

    fn get_last(&mut self)->Value{
        self.stack.pop().expect("stack underflow")
    }

    fn get_last_2(&mut self)->(Value, Value){
        let last = self.get_last();
        let second_last = self.get_last();

        (second_last, last)
    }
}

fn operate_unary(val1: Value, span: Span) -> Result<Value, RuntimeError>{
    match val1 {
        Value::Int(i) =>{
            let val = i.checked_neg();
            check_overflow(val, span)
        },
        Value::Float(f) => Ok(Value::Float(-f)),
        Value::Bool(_) => todo!(),
    }
}

fn operate_binary(val1: Value, val2: Value, op: OpCode, span: Span)->Result<Value, RuntimeError>{
    match (val1, val2){
        (Value::Int(v1), Value::Int(v2)) => operate_two_integers(v1, v2, op, span),
        (Value::Int(v1), Value::Float(v2)) => operate_two_floats(v1 as f64, v2, op, span),
        (Value::Float(v1), Value::Int(v2)) => operate_two_floats(v1, v2 as f64, op, span),
        (Value::Float(v1), Value::Float(v2)) => operate_two_floats(v1, v2, op, span),
        (Value::Int(_), Value::Bool(_)) => type_mismatch(span),
        (Value::Float(_), Value::Bool(_)) => type_mismatch(span),
        (Value::Bool(_), Value::Int(_)) => type_mismatch(span),
        (Value::Bool(_), Value::Float(_)) => type_mismatch(span),
        (Value::Bool(v1), Value::Bool(v2)) => operate_two_bools(v1, v2, op, span),
    }
}

fn operate_two_integers(v1: i64, v2: i64, op: OpCode, span: Span) -> Result<Value, RuntimeError>{
    let res = match op {
        OpCode::Add =>{
            v1.checked_add(v2)
        },
        OpCode::Sub => {
            v1.checked_sub(v2)
        },
        OpCode::Mul =>  {
            v1.checked_mul(v2)
        }
        OpCode::Div => {
            if v2 == 0 {
                return Err(RuntimeError::DivideByZero {span});
            }
            v1.checked_div(v2)
        }
        OpCode::Const(_) | OpCode::Neg | OpCode::Not => {unreachable!()},
    };
    check_overflow(res, span)
}

fn check_overflow(op: Option<i64>, span: Span) -> Result<Value, RuntimeError>{
    match op{
        Some(val) => Ok(Value::Int(val)),
        None => Err(RuntimeError::Overflow { span }),
    }
}

fn operate_two_floats(v1: f64, v2: f64, op: OpCode, span: Span) -> Result<Value, RuntimeError>{
    let res = match op {
        OpCode::Add => v1 + v2,
        OpCode::Sub => v1 - v2,
        OpCode::Mul => v1 * v2,
        OpCode::Div => {
            if v2 == 0.0{
                return Err(RuntimeError::DivideByZero{span})
            }
            v1 / v2
        },
        OpCode::Const(_) | OpCode::Neg | OpCode::Not => {unreachable!()},
    };

    if !res.is_finite(){
        return Err(RuntimeError::Overflow{span});
    }

    Ok(Value::Float(res))
}

fn type_mismatch(span: Span) -> Result<Value, RuntimeError>{
    Err(RuntimeError::TypeMismatch { span })
}

fn operate_two_bools(v1: bool, v2: bool, op: OpCode, span: Span) -> Result<Value, RuntimeError>{
    match op {
        OpCode::Const(_) => todo!(),
        OpCode::Add => todo!(),
        OpCode::Sub => todo!(),
        OpCode::Mul => todo!(),
        OpCode::Div => todo!(),
        OpCode::Neg => todo!(),
        OpCode::Not => todo!(),
    }
}
