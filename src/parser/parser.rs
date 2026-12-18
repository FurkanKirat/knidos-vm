use crate::error::ParseError;
use crate::parser::expr::{BinaryOperator, Expr, UnaryOp};
use crate::lexer::token::{Token, TokenKind};
use crate::parser::power_table;

struct Parser{
    tokens: Vec<Token>,
    current: usize
}

pub fn parse(tokens: Vec<Token>) -> Result<Expr, ParseError>{
    let mut parser = Parser {tokens, current: 0};
    parser.parse_internal()
}

impl Parser{
    
    fn parse_internal(&mut self) -> Result<Expr, ParseError>{

        let expr = self.parse_expr(0)?;

        let last = self.peek();
        if last.kind != TokenKind::Eof{
            return Result::Err(ParseError::End {span: last.span})
        }

        Ok(expr)
    }

    fn parse_expr(&mut self, min_bp: u8) -> Result<Expr, ParseError>{
        let prefix_token = self.advance();
        let span = prefix_token.span;

        let prefix_expr: Result<Expr, ParseError> = match prefix_token.kind {
            TokenKind::Integer(i) => {Ok(Expr::from_int_literal(i, prefix_token.span))}
            TokenKind::Float(f) => {Ok(Expr::from_float_literal(f, prefix_token.span))}
            TokenKind::Bool(b) => {Ok(Expr::from_bool_literal(b, prefix_token.span))}
            TokenKind::Plus | TokenKind::Minus | TokenKind::Not => {
                let op = token_to_unary(prefix_token);
                let operand = self.parse_expr(power_table::unary_power(op.unwrap()))?;
                let operand_span = operand.span();
                Ok(Expr::from_unary(
                    op.unwrap(),
                    operand, 
                    span.merge(operand_span)
                ))
                
            }
            TokenKind::LParen => {
                 let left = self.parse_expr(0)?;
                 self.expect(TokenKind::RParen)?;
                 Ok(left)
            }

            TokenKind::Star | TokenKind::Slash | TokenKind::RParen | TokenKind::Eof | TokenKind::Equals |
            TokenKind::Greater | TokenKind::Less | TokenKind::GreaterEq | TokenKind::LessEq | TokenKind::NotEq |
            TokenKind::Assignment | TokenKind::Or | TokenKind::And | TokenKind::Xor=> {
                Err(ParseError::ExpectedExpression {  
                    found: prefix_token.kind, span: prefix_token.span
                })
            }
            TokenKind::Identifier(_) => todo!(),
            TokenKind::Keyword(_) => todo!(),
        };
        
        let mut lhs = prefix_expr?;
        loop{
            
            let next = self.peek();
            let next_op = token_to_binary(next);
            let Some(next_op) = next_op else{
                return Ok(lhs);
            };
            
            if power_table::binary_left_power(next_op) < min_bp{
                return Ok(lhs);
            }

            self.advance();
            let rhs = self.parse_expr(power_table::binary_right_power(next_op))?;
            let span = lhs.span().merge(rhs.span());
            lhs = Expr::from_binary(lhs, next_op, rhs, span);
        }
    }

    fn peek(&self) -> Token{
        self.tokens.get(self.current).unwrap().clone()
    }

    fn advance(&mut self) -> Token {
        let cur = self.peek();
        if cur.kind != TokenKind::Eof{
            self.current += 1;
        }
        cur
    }

    fn expect(&mut self, kind: TokenKind) -> Result<(), ParseError>{
        let cur = self.peek();
        if cur.kind != kind{
            return Err(ParseError::UnexpectedToken {expected: kind, found: cur.kind, span: cur.span })
        }
        else{
            self.advance();
        }
        Ok(())
    }
}

fn token_to_binary(token: Token) -> Option<BinaryOperator>{
    match token.kind {
        TokenKind::Plus => {Some(BinaryOperator::Add)}
        TokenKind::Minus => {Some(BinaryOperator::Sub)}
        TokenKind::Star => {Some(BinaryOperator::Mul)}
        TokenKind::Slash => {Some(BinaryOperator::Div)}

        TokenKind::Or => {Some(BinaryOperator::Or)}
        TokenKind::And => {Some(BinaryOperator::And)}
        TokenKind::Xor => {Some(BinaryOperator::Xor)}

        TokenKind::Equals => {Some(BinaryOperator::Equals)}
        TokenKind::Greater => {Some(BinaryOperator::Greater)}
        TokenKind::Less => {Some(BinaryOperator::Less)}
        TokenKind::GreaterEq => {Some(BinaryOperator::GreaterEq)}
        TokenKind::LessEq => {Some(BinaryOperator::LessEq)}
        TokenKind::NotEq => {Some(BinaryOperator::NotEq)}
        
        _ => {None}
    }
}

fn token_to_unary(token: Token) -> Option<UnaryOp>{
    match token.kind {
        TokenKind::Plus => {Some(UnaryOp::Plus)}
        TokenKind::Minus => {Some(UnaryOp::Minus)}
        TokenKind::Not => {Some(UnaryOp::Not)}
        _ => {None}
    }
}