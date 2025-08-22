use crate::parser::Node;

pub fn eval(ast: Node) -> String {
    match ast {
        Node::Expr(node) => eval(*node),
        Node::Word(s) => s,
    }
}
