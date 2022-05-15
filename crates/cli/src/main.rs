use frost::lexer::*;

fn main() {
    let mut lexer = Lexer::new("test = '");

    lexer.scan();

    for error in lexer.errors {
        println!("{}", error);
    }
}
