use crate::parser::expr::{BinaryOperator, UnaryOp};

enum Side{
    Left,
    Right
}
enum OpOrder{
    Logical,
    Comparison,
    Arithmetic,
    Multiplicative,
    Unary
}

pub fn binary_left_power(op: BinaryOperator) -> u8{
    binary_power(op, Side::Left)
}

pub fn binary_right_power(op: BinaryOperator) -> u8{
    binary_power(op, Side::Right)
}

pub fn unary_power(op: UnaryOp) -> u8{
    let res = match op{
        UnaryOp::Plus
        | UnaryOp::Minus
        | UnaryOp::Not => OpOrder::Unary,
    };
    res as u8 * 2
}

fn binary_power(op: BinaryOperator, side: Side) -> u8{
    let order = match op {
        BinaryOperator::Add | BinaryOperator::Sub => OpOrder::Arithmetic,

        BinaryOperator::Mul | BinaryOperator::Div => OpOrder::Multiplicative,

        BinaryOperator::Equals 
        | BinaryOperator::Greater
        | BinaryOperator::Less
        | BinaryOperator::GreaterEq
        | BinaryOperator::LessEq
        | BinaryOperator::NotEq => OpOrder::Comparison,

        BinaryOperator::Or 
        | BinaryOperator::And
        | BinaryOperator::Xor => OpOrder::Logical,
    };

    match side {
        Side::Left => order as u8 * 2,
        Side::Right => order as u8 * 2 + 1,
    }
}