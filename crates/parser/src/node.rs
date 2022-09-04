#[derive(Debug)]
pub enum Node<'a> {
    ModuleDefinition {
        name: &'a [u8],
        children: Vec<Node<'a>>,
    },
    EmptyModuleDefinition {
        children: Vec<Node<'a>>,
    },
}
