use std::iter::Peekable;
use std::str::{CharIndices, Chars};
use crate::error::LexError;
use crate::token::{Span, Token, TokenKind};

pub fn tokenize(input: &str) -> Result<Vec<Token>, LexError>{
    let mut tokens = Vec::new();
    let mut chars = input.char_indices().peekable();

    while let Some(&(index, c)) = chars.peek() {
        match c{
            ' ' |  '\t' | '\n' | '\r'=> {chars.next();},
            '0'..='9' => tokens.push(read_num(input, &mut chars)?),
            '+' | '-' | '*' | '/' | '(' | ')' => tokens.push(read_operator(&mut chars)),
            _ => return Err(LexError::UnexpectedChar {ch: c, index})
        }
    }

    Ok(tokens)
}

pub fn tokenize_kind(input: &str) -> Result<Vec<TokenKind>, LexError>{
    let tokens = tokenize(input);
    let mut token_kinds = Vec::new();

    for t in  tokens?{
        token_kinds.push(t.kind);
    }

    Ok(token_kinds)
}
fn read_num(input: &str, chars: &mut Peekable<CharIndices>) -> Result<Token, LexError>{
    let start = chars.peek().unwrap().0;

    let mut full: Option<i64> = None;
    let mut decimal: Option<i64> = None;
    let mut decimal_count: Option<i64> = None;

    read_num_part(&mut full, chars)?;

    if let Some(&(dot_idx, '.')) = chars.peek() {
        chars.next();
        decimal_count = Some(read_num_part(&mut decimal, chars)?);
    }

    let end = chars.peek().map(|&(idx, _)| idx).unwrap_or(input.len());
    let span = Span { start, end };

    match (full, decimal){
        (Some(f), Some(d)) =>{
            let mut value: f64 = f as f64;
            value += d as f64 / 10_f64.powi(decimal_count.unwrap() as i32);

            Ok(Token {kind: TokenKind::Float(value), span})
        },
        (Some(f), None) =>{
            match decimal_count {
                Some(_) => Err(LexError::InvalidNumber {span}),
                None => Ok(Token {kind: TokenKind::Integer(f), span})
            }

        },
        _ => unreachable!("read_num should start with digits")
    }
}

fn read_num_part(full: &mut Option<i64>, chars: &mut Peekable<CharIndices>) -> Result<i64, LexError>{
    let mut count: i64 = 0;
    while let Some(&(index, c)) = chars.peek() {
        if !c.is_digit(10) {
            break;
        }
        let x_numeric = c.to_digit(10).unwrap() as i64;
        let next = full
            .unwrap_or(0)
            .checked_mul(10)
            .and_then(|v| v.checked_add(x_numeric))
            .ok_or(LexError::InvalidNumber {span: Span{start: index - count as usize, end: index} })?;
        *full = Some(next);

        chars.next();
        count += 1;
    }
    Ok(count)
}

fn read_operator(chars: &mut Peekable<CharIndices>) -> Token{
    let (index, c) = chars.next().expect("There should be an element after peek");
    let token = match c{
        '+' => TokenKind::Plus,
        '-' => TokenKind::Minus,
        '*' => TokenKind::Star,
        '/' => TokenKind::Slash,

        '(' => TokenKind::LParen,
        ')' => TokenKind::RParen,

        _ => unreachable!()
    };

    Token {
        kind: token,
        span: Span{start: index, end: index + 1}
    }
}