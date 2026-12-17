use crate::parser::expr::{BinaryOperator, UnaryOp};

const BINARY_TABLE: &[(BinaryOperator, u8, u8)] = &[
    // + -
    (BinaryOperator::Add, 2, 3),
    (BinaryOperator::Sub, 2, 3),

    // * /
    (BinaryOperator::Mul, 4, 5),
    (BinaryOperator::Div, 4, 5),

    (BinaryOperator::Or, 0, 1),
    (BinaryOperator::And, 0, 1),
    (BinaryOperator::Xor, 0, 1)
];

const UNARY_TABLE: &[(UnaryOp, u8)] = &[
    (UnaryOp::Minus, 5),
    (UnaryOp::Plus, 5),
    (UnaryOp::Not, 5)
];

pub fn binary_left_power(op: BinaryOperator) -> u8{
    search_binary(op).1
}

pub fn binary_right_power(op: BinaryOperator) -> u8{
    search_binary(op).2
}

pub fn unary_prefix_power(op: UnaryOp) -> u8{
    search_unary(op)
}

fn search_unary(op: UnaryOp) -> u8{
    for b in UNARY_TABLE{
        if b.0 == op{
            return b.1
        }
    }

    unreachable!("Operator: {} has no record on power_table", op)
}
fn search_binary(op: BinaryOperator) -> (BinaryOperator, u8, u8){
    for b in BINARY_TABLE{
        if b.0 == op{
            return *b
        }
    }

    unreachable!("Operator: {} has no record on power_table", op)
}