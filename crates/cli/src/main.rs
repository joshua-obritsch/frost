use frost::lexer::*;

fn main() {
    let mut lexer = Lexer::new("test = 'a");

    if let Err(error) = lexer.scan() {
        println!("{}", error);
    }
}
