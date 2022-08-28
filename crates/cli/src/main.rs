use lexer::lexer::*;

fn main() {
    let mut lexer = Lexer::new("test =\n    1.3e+g");

    //lexer.scan();

    //println!("{:?}", lexer.tokens);

    if let Err(error) = lexer.scan() {
        println!("{}", error);
    }
}
