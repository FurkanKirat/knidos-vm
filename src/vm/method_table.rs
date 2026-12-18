use crate::{compiler::chunk::{ArithmeticOp, ComparisonOp, EqualityOp, LogicalOp, OpCode, Value}, error::RuntimeError, span::Span, vm::method_table::ValuePair::{BoolPair, DifferentPair, FloatPair, IntPair}};

enum ValuePair{
    IntPair(i64, i64),
    FloatPair(f64, f64),
    BoolPair(bool, bool),
    DifferentPair
}

// Unary
pub fn operate_unary(val1: Value, op: OpCode, span: Span) -> Result<Value, RuntimeError>{
    match op{
        OpCode::Not => {
            match val1 {
                Value::Bool(b) => Ok(Value::Bool(!b)),
                _ => undefined_operator(span)
            }
        },
        OpCode::Neg => {
            match val1{
                Value::Int(i) =>{
                    let val = i.checked_neg();
                    check_overflow(val, span)
                },
                Value::Float(f) => Ok(Value::Float(-f)),
                _ => undefined_operator(span)
            }
        },

        _ => unreachable!()
    }
}

// Binary
fn to_pair(val1: Value, val2: Value) -> ValuePair{
    match (val1, val2) {
        (Value::Int(v1), Value::Int(v2)) => IntPair(v1, v2),
        (Value::Int(v1), Value::Float(v2)) => FloatPair(v1 as f64, v2),
        (Value::Float(v1), Value::Int(v2)) => FloatPair(v1, v2 as f64),
        (Value::Float(v1), Value::Float(v2)) => FloatPair(v1, v2),
        (Value::Bool(v1), Value::Bool(v2)) => BoolPair(v1, v2),
        _ => DifferentPair
    }
}

pub fn operate_binary(val1: Value, val2: Value, op: OpCode, span: Span)->Result<Value, RuntimeError>{
    let pair = to_pair(val1, val2);

    match op {
        OpCode::ArithmeticOp(arithmetic_op) => op_arithmetic_pair(pair, arithmetic_op, span),
        OpCode::LogicalOp(logical_op) => op_logical_pair(pair, logical_op, span),
        OpCode::ComparisonOp(comparison_op) => op_comparison_pair(pair, comparison_op, span),
        OpCode::EqualityOp(equality_op) => op_equality_pair(pair, equality_op, span),
        _ => unreachable!()
    }
}

// Pair Methods
fn op_arithmetic_pair(pair: ValuePair, op: ArithmeticOp, span: Span) -> Result<Value, RuntimeError>{
    match pair {
        IntPair(v1, v2) => op_arithmetic_int(v1, v2, op, span),
        FloatPair(v1, v2) => op_arithmetic_float(v1, v2, op, span),
        _ => undefined_operator(span),
    }
}

fn op_logical_pair(pair: ValuePair, op: LogicalOp, span: Span) -> Result<Value, RuntimeError>{
    match pair {
        BoolPair(v1, v2) => {
            match op {
                LogicalOp::Or => Ok(Value::Bool(v1 || v2)),
                LogicalOp::And => Ok(Value::Bool(v1 && v2)),
                LogicalOp::Xor => Ok(Value::Bool(v1 ^ v2)),
            }
        },
        _ => undefined_operator(span),
    }
}

fn op_comparison_pair(pair: ValuePair, op: ComparisonOp, span: Span) -> Result<Value, RuntimeError>{
    match pair {
        IntPair(v1, v2) => op_comparison(v1, v2, op),
        FloatPair(v1, v2) => op_comparison(v1, v2, op),
        _ => undefined_operator(span)
    }
}

fn op_equality_pair(pair: ValuePair, op: EqualityOp, span: Span) -> Result<Value, RuntimeError>{
    match pair {
        IntPair(v1, v2) => op_equality(v1, v2, op),
        FloatPair(v1, v2) => op_equality(v1, v2, op),
        BoolPair(v1,v2) => op_equality(v1, v2, op),
        _ => undefined_operator(span)
    }
}

// Helper Methods
fn op_arithmetic_int(v1: i64, v2: i64, op: ArithmeticOp, span: Span) -> Result<Value, RuntimeError>{
    let res = match op {
        ArithmeticOp::Add =>{
            v1.checked_add(v2)
        },
        ArithmeticOp::Sub => {
            v1.checked_sub(v2)
        },
        ArithmeticOp::Mul =>  {
            v1.checked_mul(v2)
        }
        ArithmeticOp::Div => {
            if v2 == 0 {
                return Err(RuntimeError::DivideByZero {span});
            }
            v1.checked_div(v2)
        }
    };
    check_overflow(res, span)
}

fn check_overflow(op: Option<i64>, span: Span) -> Result<Value, RuntimeError>{
    match op{
        Some(val) => Ok(Value::Int(val)),
        None => Err(RuntimeError::Overflow { span }),
    }
}

fn op_arithmetic_float(v1: f64, v2: f64, op: ArithmeticOp, span: Span) -> Result<Value, RuntimeError>{
    let res = match op {
        ArithmeticOp::Add => v1 + v2,
        ArithmeticOp::Sub => v1 - v2,
        ArithmeticOp::Mul => v1 * v2,
        ArithmeticOp::Div => {
            if v2 == 0.0{
                return Err(RuntimeError::DivideByZero{span})
            }
            v1 / v2
        },
    };

    if !res.is_finite(){
        return Err(RuntimeError::Overflow{span});
    }

    Ok(Value::Float(res))
}

fn op_comparison<T: PartialOrd>(v1: T, v2:T, op: ComparisonOp) -> Result<Value, RuntimeError>{
    let res = match op {
        ComparisonOp::Greater => v1 > v2,
        ComparisonOp::GreaterEq => v1 >= v2,
        ComparisonOp::Less => v1 < v2,
        ComparisonOp::LessEq => v1 <= v2
    };
    Ok(Value::Bool(res))
}

fn op_equality<T: PartialEq>(v1: T, v2: T, op: EqualityOp) -> Result<Value, RuntimeError>{
    let res = match op {
        EqualityOp::Equals => v1 == v2,
        EqualityOp::NotEq => v1 != v2,
    };
    Ok(Value::Bool(res))
}

// Err Helper
fn undefined_operator(span: Span) -> Result<Value, RuntimeError>{
    Err(RuntimeError::UndefinedOperator { span })
}
