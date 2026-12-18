use crate::{compiler::chunk::{Chunk, OpCode, Value}, error::RuntimeError, vm::method_table};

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
                OpCode::ArithmeticOp(_) | OpCode::ComparisonOp(_) | OpCode::EqualityOp(_) | OpCode::LogicalOp(_) => {
                    let (second, last) = self.get_last_2();
                    let val = method_table::operate_binary(
                        second, 
                        last, 
                        op,
                        span
                    );
                    self.stack.push(val?);
                },
                OpCode::Neg | OpCode::Not => {
                    let last = self.get_last();
                    let val = method_table::operate_unary(last, op, span)?;
                    self.stack.push(val);
                }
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