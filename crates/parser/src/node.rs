#[derive(Debug)]
pub enum Node<'a> {
    ModuleDeclaration {
        name: Vec<u8>,
        children: Vec<Node<'a>>,
    },
    EmptyModuleDeclaration {
        children: Vec<Node<'a>>,
    },
    ImportDeclaration {
        module_name: Vec<u8>,
        qualified_name: Option<Vec<u8>>,
        imports: Option<Vec<&'a [u8]>>,
    },
}
