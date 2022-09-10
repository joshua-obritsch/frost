use lexer::lexer::*;
use parser::parser::*;

fn main() {
    let mut lexer = Lexer::new("module Main\n\nimport\n\nimport\n\nimport\n\nimport\n\nimport");

    lexer.scan();

    //for token in lexer.tokens {
    //println!("{:?}", token);
    //}

    let mut parser = Parser::from_tokens(lexer.tokens);

    parser.parse();

    println!("{:?}", parser.nodes);
}
