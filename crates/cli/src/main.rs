use lexer::lexer::*;

fn main() {
    let mut lexer = Lexer::new("test =\n    0x7f2Br");

    //lexer.scan();

    //println!("{:?}", lexer.tokens);

    if let Err(error) = lexer.scan() {
        println!("{}", error);
    }
}
