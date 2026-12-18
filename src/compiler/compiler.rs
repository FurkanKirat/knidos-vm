use crate::parser::expr::{BinaryOperator, Expr, ExprKind, UnaryOp};
use crate::compiler::chunk::{ArithmeticOp, Chunk, ComparisonOp, EqualityOp, LogicalOp, OpCode, Value};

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
        BinaryOperator::Add => OpCode::ArithmeticOp(ArithmeticOp::Add),
        BinaryOperator::Sub => OpCode::ArithmeticOp(ArithmeticOp::Sub),
        BinaryOperator::Mul => OpCode::ArithmeticOp(ArithmeticOp::Mul),
        BinaryOperator::Div => OpCode::ArithmeticOp(ArithmeticOp::Div),

        BinaryOperator::Equals => OpCode::EqualityOp(EqualityOp::Equals),
        BinaryOperator::NotEq => OpCode::EqualityOp(EqualityOp::NotEq),

        BinaryOperator::Greater => OpCode::ComparisonOp(ComparisonOp::Greater),
        BinaryOperator::Less => OpCode::ComparisonOp(ComparisonOp::Less),
        BinaryOperator::GreaterEq => OpCode::ComparisonOp(ComparisonOp::GreaterEq),
        BinaryOperator::LessEq => OpCode::ComparisonOp(ComparisonOp::LessEq),

        BinaryOperator::Or => OpCode::LogicalOp(LogicalOp::Or),
        BinaryOperator::And => OpCode::LogicalOp(LogicalOp::And),
        BinaryOperator::Xor => OpCode::LogicalOp(LogicalOp::Xor),
    }
}

