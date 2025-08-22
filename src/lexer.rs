use std::{iter::Peekable, str::Chars};

#[derive(Debug, PartialEq)]
pub enum Token {
    Open,
    Close,
    Word(String),
}

fn lex_word(expression: &mut Peekable<Chars>) -> Token {
    let mut word: String = String::new();
    while let Some(c) =
        expression.next_if(|c| *c != '(' && *c != ')' && !c.is_whitespace() && !c.is_numeric())
    {
        word.push(c);
    }
    return Token::Word(word);
}

fn lex_helper(expression: &mut Peekable<Chars>) -> Vec<Token> {
    let mut tokens: Vec<Token> = Vec::new();
    while let Some(c) = expression.peek() {
        match c {
            ch if ch.is_whitespace() => {
                expression.next();
            }
            '(' => {
                tokens.push(Token::Open);
                expression.next();
            }
            ')' => {
                tokens.push(Token::Close);
                expression.next();
            }
            _ if !c.is_whitespace() => {
                tokens.push(lex_word(expression));
            }
            _ => {
                expression.next();
            }
        }
    }
    return tokens;
}

pub fn lex(expression: String) -> Vec<Token> {
    return lex_helper(&mut expression.chars().peekable());
}
