use std::collections::HashMap;

use crate::globals::map::carrier::Carrier;
use crate::globals::orientation::{flip_orientation, Orientation};
use crate::logic::algo::shortest_path::Dijkstra;
use crate::logic::graph::graph::Graph;
use crate::logic::graph::node::NodeType;

pub struct Traversal<'a> {
    active_carrier: usize,
    /// Template graph: never edited, used for lookups/translation only.
    template_graph: &'a Graph,
    carriers: Vec<&'a mut Carrier>,
    /// Live storage state: storage node id -> container ids.
    container_mapping: HashMap<usize, Vec<usize>>,
    /// Destination node -> copy of the graph with the shortest paths towards it.
    solved_graphs: HashMap<usize, Graph>,
}

impl<'a> Traversal<'a> {
    pub fn new(graph: &'a Graph, mut carriers: Vec<&'a mut Carrier>, container_mapping: HashMap<usize, Vec<usize>>) -> Self {
        for carrier in carriers.iter_mut() {
            let node_id = graph
                .get_nodes()
                .into_iter()
                .find(|n| *n.get_coords() == carrier.get_central_coordinates())
                .map(|n| n.get_node_id())
                .expect("carrier does not stand on a node");
            carrier.set_current_node_position(node_id);
        }

        Traversal {
            active_carrier: carriers.first().map_or(0, |c| c.get_id()),
            template_graph: graph,
            carriers,
            container_mapping: container_mapping,
            solved_graphs: HashMap::new(),
        }
    }

    pub fn get_carrier_ids(&self) -> Vec<usize> {
        self.carriers.iter().map(|c| c.get_id()).collect()
    }

    pub fn get_carrier_crane_id(&self, carrier_id: usize) -> Option<usize> {
        self.carriers.iter()
            .find(|c| c.get_id() == carrier_id)
            .map(|c| c.get_assignment())
    }

}
