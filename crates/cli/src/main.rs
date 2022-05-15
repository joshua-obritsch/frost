use frost::lexer::*;

fn main() {
    let mut lexer = Lexer::new("{-");

    if let Err(error) = lexer.scan() {
        println!("{}", error);
    }
}
