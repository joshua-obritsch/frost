use frost::lexer::*;

fn main() {
    let mut lexer = Lexer::new("test = 3.");

    if let Err(error) = lexer.scan() {
        println!("{}", error);
    }
}
