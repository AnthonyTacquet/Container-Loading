
pub struct Bubble {
    owner_node: usize,
    sub_nodes: Vec<usize>
}

impl Bubble {
    pub fn new(owner_node: usize, sub_nodes: Vec<usize>) -> Bubble {
        Bubble {
            owner_node,
            sub_nodes
        }
    }

    pub fn get_sub_nodes(&self) -> &Vec<usize> {
        &self.sub_nodes
    }
}