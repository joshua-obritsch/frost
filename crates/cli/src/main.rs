use lexer::lexer::*;

fn main() {
    let mut lexer = Lexer::new("  \n let test = 5");

    lexer.scan();

    println!("{:?}", lexer.tokens);

    if let Err(error) = lexer.scan() {
        println!("{}", error);
    }
}
