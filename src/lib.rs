mod eval;
mod lexer;
mod parser;

#[cfg(test)]
mod tests {
    use crate::eval::eval;
    use crate::lexer::{Token, lex};
    use crate::parser::{Node, parse};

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
    fn test_parse() {
        assert_eq!(
            Node::Word(String::from("meow")),
            parse(vec![Token::Word(String::from("meow"))])
        );
        assert_eq!(
            Node::Expr(Box::new(Node::Expr(Box::new(Node::Expr(Box::new(
                Node::Word(String::from("cat"))
            )))))),
            parse(vec![
                Token::Open,
                Token::Open,
                Token::Open,
                Token::Word(String::from("cat")),
                Token::Close,
                Token::Close,
                Token::Close
            ])
        );
    }

    #[test]
    fn test_eval() {
        assert_eq!("meow", eval(Node::Word(String::from("meow"))));
        assert_eq!(
            "cat",
            eval(Node::Expr(Box::new(Node::Expr(Box::new(Node::Expr(
                Box::new(Node::Word(String::from("cat")))
            ))))))
        );
    }

    #[test]
    fn test_all() {
        assert_eq!("meow", eval(parse(lex(String::from("meow")))));
        assert_eq!("cat", eval(parse(lex(String::from("(((cat)))")))));
    }
}
