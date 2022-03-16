/// Frost parser: recursive descent implementation.

struct Parser<'a> {
    string: &'a str,
}

#[derive(Debug)]
enum Node {
    NumericLiteral(f64),
}

impl<'a> Parser<'a> {
    /// Parses a string into an AST.
    fn parse(string: &'a str) -> Node {
        Parser { string }.program()
    }

    /// Main entry point.
    ///
    /// Program
    ///   : NumericLiteral
    ///   ;
    fn program(&self) -> Node {
        self.numericLiteral()
    }

    /// NumericLiteral
    ///   : NUMBER
    ///   ;
    fn numericLiteral(&self) -> Node {
        if let Ok(number) = self.string.parse::<f64>() {
            return Node::NumericLiteral(number);
        }

        panic!("");
    }
}

fn main() {
    let ast = Parser::parse("1231");

    println!("{:?}", ast);
}

/*
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_numeric_literal() {
        assert_eq!(eval("1"), "1");
    }

    #[test]
    fn evaluates_string_literal() {
        assert_eq!(eval("\"hello\""), "hello");
    }
}
*/
