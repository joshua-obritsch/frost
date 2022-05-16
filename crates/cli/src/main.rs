use frost::lexer::*;

fn main() {
    let mut lexer = Lexer::new("test = '\\u{555555}'");

    if let Err(error) = lexer.scan() {
        println!("{}", error);
    }
}
