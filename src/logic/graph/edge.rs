use crate::globals::orientation::Orientation;

#[derive(Clone)]
pub struct Edge {
    source_node_id: usize,
    target_node_id: usize,
    orientation_source_wst_target: Orientation, // Source orientation with respect to target
    weight: i32,
}

impl Edge {
    pub fn new(source_node_id: usize, target_node_id: usize,orientation: Orientation, weight: i32) -> Self {
        Edge{ source_node_id, target_node_id, orientation_source_wst_target: orientation, weight }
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

    pub fn set_weight(&mut self, new_weight: i32) {
        self.weight = new_weight;
    }

    pub fn get_orientation_source_wst_target(&self) -> &Orientation {
        &self.orientation_source_wst_target
    }
}