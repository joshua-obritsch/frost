use frost::lexer::*;

fn main() {
    let mut lexer = Lexer::new("test = '\\u{1fffff}'");

    if let Err(error) = lexer.scan() {
        println!("{}", error);
    }
}
