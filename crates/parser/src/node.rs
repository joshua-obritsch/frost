#[derive(Debug)]
pub enum Node<'a> {
    ModuleDeclaration {
        name: &'a [u8],
        children: Vec<Node<'a>>,
    },
    EmptyModuleDeclaration {
        children: Vec<Node<'a>>,
    },
}
