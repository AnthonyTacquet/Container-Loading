use crate::globals::map::carrier::Carrier;
use crate::globals::orientation::{flip_orientation, Orientation};
use crate::logic::algo::shortest_path::Dijkstra;
use crate::logic::graph::graph::Graph;
use crate::logic::graph::node::Node;

pub struct Traversal<'a> {
    current_node_position: usize,
    orientation: Orientation,
    container_id: Option<usize>,
    algo: Dijkstra<'a>,
}

impl<'a> Traversal<'a> {
    pub fn new(graph: &'a mut Graph, carrier: &Carrier) -> Traversal<'a> {
        let current_node_position = graph
            .get_nodes()
            .iter()
            .find(|n| *n.get_coords() == carrier.get_coords())
            .map(|n| n.get_node_id())
            .unwrap_or(0);

        Traversal {
            current_node_position,
            orientation: Orientation::South,
            container_id: None,
            algo: Dijkstra::new(graph),
        }
    }

    pub fn solve(&mut self, destination_id: usize) {
        self.algo.solve(destination_id);
    }

    pub fn get_parent(&self) -> Option<&Node> {
        let parent_id = self.get_current().get_pi()?;
        self.algo.get_graph().get_nodes().get(parent_id).copied()
    }

    pub fn get_current(&self) -> &Node {
        self.algo.get_graph().get_nodes()[self.current_node_position]
    }

    pub fn get_carrier_direction(&self) -> &Orientation {
        &self.orientation
    }

    pub fn get_next_path_direction(&self) -> Option<Orientation> {
        let from = self.current_node_position;
        let graph = self.algo.get_graph();
        let to = graph.get_nodes()[from].get_pi()?;
        let edge = graph.get_edge(to, from)?;

        let orientation = *edge.get_orientation_source_wst_target();

        Some(if to == edge.get_source_node_id() {
            orientation
        } else {
            flip_orientation(orientation)
        })
    }


}