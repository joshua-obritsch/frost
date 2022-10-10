#[derive(Debug)]
pub enum Node {
    ModuleDeclaration { name: Vec<u8>, children: Vec<Node> },
    EmptyModuleDeclaration { children: Vec<Node> },
}
