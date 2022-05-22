use lexer::lexer::*;

fn main() {
    let mut lexer = Lexer::new("test = '\\u{}");

    if let Err(error) = lexer.scan() {
        println!("{}", error);
    }
}
