use crate::parser::expr::{BinaryOperator, Expr, ExprKind, UnaryOp};
use crate::compiler::chunk::{Chunk, OpCode, Value};

pub fn compile(expr: &Expr) -> Chunk{
    let mut chunk = Chunk::new();
    compile_recursive(&expr, &mut chunk);
    chunk
}

fn compile_recursive(expr: &Expr, chunk: &mut Chunk){
    let span = expr.span();
    match expr.kind(){
        ExprKind::FloatLiteral(f) =>{
            chunk.emit_constant(Value::Float(*f), span);
        },
        ExprKind::IntLiteral(i) => {
            chunk.emit_constant(Value::Int(*i), span);
        },
        ExprKind::BoolLiteral(b) => chunk.emit_constant(Value::Bool(*b), span),
        ExprKind::Unary { op, operand } => {
            compile_recursive(operand, chunk);

            match *op {
                UnaryOp::Plus => {},
                UnaryOp::Minus => chunk.add_op(OpCode::Neg, span),
                UnaryOp::Not => chunk.add_op(OpCode::Not, span),
            }
        },
        ExprKind::Binary { op, l, r } => {
            compile_recursive(l, chunk);
            compile_recursive(r, chunk);

            chunk.add_op(binary_op_to_op_code(*op), span);
        },
        
    }
}

fn binary_op_to_op_code(op: BinaryOperator) -> OpCode{
    match op{
        BinaryOperator::Add => OpCode::Add,
        BinaryOperator::Sub => OpCode::Sub,
        BinaryOperator::Mul => OpCode::Mul,
        BinaryOperator::Div => OpCode::Div,
        BinaryOperator::Equals => todo!(),
        BinaryOperator::Greater => todo!(),
        BinaryOperator::Less => todo!(),
        BinaryOperator::GreaterEq => todo!(),
        BinaryOperator::LessEq => todo!(),
        BinaryOperator::NotEq => todo!(),
        BinaryOperator::Or => OpCode::Or,
        BinaryOperator::And => OpCode::And,
        BinaryOperator::Xor => OpCode::Xor,
    }
}

