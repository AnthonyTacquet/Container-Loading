pub struct Edge {
    source_node_id: usize,
    target_node_id: usize,
    weight: i32,
}

impl Edge {
    pub fn new(source_node_id: usize, target_node_id: usize, weight: i32) -> Self {
        Edge{ source_node_id, target_node_id, weight }
    }

    pub fn get_source_node_id(&self) -> usize {
        self.source_node_id
    }

    pub fn get_target_node_id(&self) -> usize {
        self.target_node_id
    }

    pub fn get_weight(&self) -> i32 {
        self.weight
    }
}