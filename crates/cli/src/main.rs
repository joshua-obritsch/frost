use lexer::lexer::*;

fn main() {
    let mut lexer = Lexer::new("test = 5 # 5");

    if let Err(error) = lexer.scan() {
        println!("{}", error);
    }
}
