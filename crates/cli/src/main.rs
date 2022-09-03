use lexer::lexer::*;

fn main() {
    let mut lexer = Lexer::new("test =\n    \"\"\"");

    //lexer.scan();

    //println!("{:?}", lexer.tokens);

    if let Err(error) = lexer.scan() {
        println!("{}", error);
    }
}
