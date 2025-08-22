use std::{iter::Peekable, str::Chars};

#[derive(Debug, PartialEq)]
pub enum Token {
    Open,
    Close,
    Word(String),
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
            _ => {
                let mut word: String = String::new();
                loop {
                    match expression.next_if(|c| *c != '(' && *c != ')' && !c.is_whitespace()) {
                        Some(c) => word.push(c),
                        None => break,
                    }
                }
                tokens.push(Token::Word(word));
            }
        }
    }
    return tokens;
}

pub fn lex(expression: String) -> Vec<Token> {
    return lex_helper(&mut expression.chars().peekable());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lex() {
        assert_eq!(
            vec![
                Token::Open,
                Token::Word("+".to_string()),
                Token::Open,
                Token::Word("-".to_string()),
                Token::Word("5".to_string()),
                Token::Close,
                Token::Open,
                Token::Word("*".to_string()),
                Token::Word("4".to_string()),
                Token::Word("4".to_string()),
                Token::Close,
                Token::Close
            ],
            lex(String::from("(+ (- 5) (* 4 4))"))
        );
    }

    #[test]
    fn test_parse() {}

    #[test]
    fn test_eval() {}
}
