use crate::lexer::token::TokenKind;

// IMPORTANT NOTE: Add the operators ordered by length 
const TABLE: &[(&str, TokenKind)] = &[
    ("==", TokenKind::Equals),
    (">=", TokenKind::GreaterEq),
    ("<=", TokenKind::LessEq),
    ("!=", TokenKind::NotEq),

    ("&&", TokenKind::And),
    ("||", TokenKind::Or),
    
    //singles
    ("=", TokenKind::Assignment),
    (">", TokenKind::Greater),
    ("<", TokenKind::Less),
    ("!", TokenKind::Not),

    ("+", TokenKind::Plus),
    ("-", TokenKind::Minus),
    ("*", TokenKind::Star),
    ("/", TokenKind::Slash),

    ("(", TokenKind::LParen),
    (")", TokenKind::RParen),

    ("^", TokenKind::Xor),
];

pub fn find(input: &str, index: usize) -> Option<(TokenKind, usize)>{

    for (op, kind) in TABLE{
        let op_len =  op.len();
        if let Some(st) = input.get(index..(index + op_len)){
            if st == *op{
                return Some((kind.clone(), op_len));
            }
            
        }
    }

    None
}