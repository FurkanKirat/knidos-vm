use crate::lexer::token::{Keyword, TokenKind};

static TABLE: &[(&str, TokenKind)] = &[
    ("let", TokenKind::Keyword(Keyword::Let)),
    ("true", TokenKind::Bool(true)),
    ("false", TokenKind::Bool(false))
    ];

pub fn get_keyword(word: &str) -> Option<TokenKind>{
    for (keyword, kind) in TABLE{
        if *keyword == word{
            return Some(kind.clone());
        }
    }

    None
}