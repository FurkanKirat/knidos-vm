use crate::token::TokenKind;

pub struct Ast{
    data: Vec<AstNode>,
    head: Option<usize>
}

impl Ast{
    pub fn new (tokens : Vec<TokenKind>) -> Ast{
        let len = tokens.len();
        let mut node_list = Vec::<AstNode>::new();
        for (i, val) in tokens.iter().enumerate(){
            node_list.push(
                AstNode
                {
                    token: val.clone(),
                    index: i
                }
            );
        }
        Ast{
            data: node_list,
            head: {
                if len > 0{
                    Some(0)
                }
                else {
                    None
                }
            }
        }
    }
}

struct AstNode{
    token: TokenKind,
    index: usize
}