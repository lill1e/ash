mod lexer;

#[cfg(test)]
mod tests {
    use crate::lexer::{Token, lex};

    #[test]
    fn test_lex() {
        assert_eq!(
            vec![Token::Word(String::from("meow"))],
            lex(String::from("meow"))
        );
        assert_eq!(
            vec![
                Token::Open,
                Token::Open,
                Token::Open,
                Token::Word(String::from("cat")),
                Token::Close,
                Token::Close,
                Token::Close
            ],
            lex(String::from("(((cat)))"))
        );
    }

    #[test]
    fn test_parse() {}

    #[test]
    fn test_eval() {}
}
