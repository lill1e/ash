mod lexer;

#[cfg(test)]
mod tests {
    use crate::lexer::{Token, lex};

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
