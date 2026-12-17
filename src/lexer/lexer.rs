use std::iter::Peekable;
use std::str::{CharIndices};
use crate::error::LexError;
use crate::span::Span;
use crate::lexer::{keyword_table, op_table};
use crate::lexer::token::{Token, TokenKind};

pub fn tokenize(input: &str) -> Result<Vec<Token>, LexError>{
    let mut tokens = Vec::new();
    let mut chars = input.char_indices().peekable();

    while let Some(&(index, c)) = chars.peek() {
        match c{
            ' ' |  '\t' | '\n' | '\r'=> {chars.next();},
            '0'..='9' => tokens.push(read_num(input, &mut chars)?),
            'a'..='z' | 'A'..='Z' => tokens.push(read_str(index, &mut chars)),
            _ => {
                if let Some((kind, len)) = op_table::find(input, index){
                    tokens.push(read_operator(kind, index, len, &mut chars))
                }
                else{
                    return Err(LexError::UnexpectedChar {ch: c, index})
                }
            }
        }
    }

    add_eof(input, &mut tokens);
    Ok(tokens)
}

#[cfg(test)]
pub fn tokenize_kind(input: &str) -> Result<Vec<TokenKind>, LexError>{
    let tokens = tokenize(input);
    let mut token_kinds = Vec::new();

    for t in  tokens?{
        token_kinds.push(t.kind);
    }

    token_kinds.remove(token_kinds.len() - 1);
    Ok(token_kinds)
}

fn add_eof(input: &str, tokens: &mut Vec<Token>){
    tokens.push(Token{kind: TokenKind::Eof, span: Span{start: input.len(), end: input.len()}})
}

fn read_num(input: &str, chars: &mut Peekable<CharIndices>) -> Result<Token, LexError>{
    let start = chars.peek().unwrap().0;
    let mut end = start;
    let mut dot_count = 0;

    while let Some(&(_, c)) = chars.peek() {
        if c == '.'{
            dot_count += 1;
        }
        else if !c.is_digit(10){
            break;
        }
        end += c.len_utf8();
        chars.next();
    }

    let slice = &input[start..end];
    let span = Span{start, end};
    if slice.ends_with('.'){
        return Err(LexError::InvalidNumber {span})
    }
    match dot_count{
        0 => Ok(
            Token {
                span,
                kind: slice
                    .parse::<i64>()
                    .map(TokenKind::Integer)
                    .map_err(|_| LexError::InvalidNumber { span })?
            }),
        1 =>
            Ok(Token {
                span,
                kind: slice
                    .parse::<f64>()
                    .ok()
                    .filter(|f| f.is_finite())
                    .map(TokenKind::Float)
                    .ok_or(LexError::InvalidNumber { span })?
            }),
        _ => Err(LexError::InvalidNumber {span})
    }
}

fn read_operator(kind: TokenKind, index: usize, len: usize, chars: &mut Peekable<CharIndices>) -> Token{
    
    for _ in 0..len{
        chars.next();
    }

    Token {
        kind,
        span: Span{start: index, end: index + len}
    }
}

fn read_str(index: usize, chars: &mut Peekable<CharIndices>) -> Token{
    let start = index;
    let mut str = String::new();
    let mut end = start;
    
    while let Some(&(idx, c)) = chars.peek(){
        if c.is_ascii_alphanumeric(){
            str.push(c);
            end = idx + c.len_utf8();
            chars.next();
        }
        else {
            break;
        }
    }

    let kind = if let Some(kw) = keyword_table::get_keyword(&str){
        kw
    }
    else{
        TokenKind::Identifier(str)
    };


    Token {
        kind: kind,
        span: Span{start, end}
    }
}