pub struct Edge {
    source_node_id: i32,
    target_node_id: i32,
    weight: f64,
}

impl Edge {
    pub fn new(source_node_id: i32, target_node_id: i32, weight: f64) -> Self {
        Edge{ source_node_id, target_node_id, weight }
    }
}