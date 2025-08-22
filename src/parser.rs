use std::{iter::Peekable, vec::IntoIter};

use crate::lexer::Token;

#[derive(Debug, PartialEq)]
pub enum Node {
    Expr(Box<Node>),
    Word(String),
}

fn parse_word(tokens: &mut Peekable<IntoIter<Token>>) -> Node {
    if let Some(token) = tokens.next_if(|token| matches!(token, Token::Word(_))) {
        match token {
            Token::Word(word) => Node::Word(word),
            _ => panic!("err"),
        }
    } else {
        panic!("err");
    }
}

fn parse_expr(tokens: &mut Peekable<IntoIter<Token>>) -> Node {
    if let Some(token) = tokens.next_if(|token| matches!(token, Token::Open)) {
        return Node::Expr(Box::new(parse_expr(tokens)));
    } else {
        return parse_word(tokens);
    }
}

fn parse_helper(tokens: &mut Peekable<IntoIter<Token>>) -> Node {
    return parse_expr(tokens);
}

pub fn parse(tokens: Vec<Token>) -> Node {
    return parse_helper(&mut tokens.into_iter().peekable());
}
