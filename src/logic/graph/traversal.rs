use crate::globals::map::carrier::Carrier;
use crate::globals::orientation::{flip_orientation, Orientation};
use crate::logic::algo::shortest_path::Dijkstra;
use crate::logic::graph::edge::Edge;
use crate::logic::graph::graph::Graph;
use crate::logic::graph::node::{Node, NodeType};

pub struct Traversal<'a> {
    current_node_position: usize,
    orientation: Orientation,
    container_id: Option<usize>,
    carrier: &'a Carrier,
    algo: Dijkstra<'a>,
}

impl<'a> Traversal<'a> {
    pub fn new(graph: &'a mut Graph, carrier: &'a Carrier) -> Traversal<'a> {
        let current_node_position = graph
            .get_nodes()
            .iter()
            .find(|n| *n.get_coords() == carrier.get_central_coordinates())
            .map(|n| n.get_node_id())
            .unwrap_or(0);

        Traversal {
            current_node_position,
            orientation: Orientation::South,
            container_id: None,
            carrier,
            algo: Dijkstra::new(graph),
        }
    }

    pub fn load(&mut self, container_id: usize, from_storage: bool) -> Result<(), String> {
        // Load the container on the carrier from the current node
        if self.container_id.is_some() {
            return Err(String::from("Carrier is already loaded"));
        }
        if from_storage {
            self.algo.get_graph_mut()
                .remove_container_from_storage(self.current_node_position, container_id);
        }

        self.container_id = Some(container_id);

        Ok(())
    }

    pub fn unload(&mut self, at_storage_unit: bool) -> Result<(), String> {
        // Unload current container at the current node
        if !self.container_id.is_some() {
            return Err(String::from("Carrier has nothing to unload"));
        }
        if at_storage_unit {
            self.algo.get_graph_mut()
                .add_container_to_storage(self.current_node_position, self.container_id.unwrap());
        }

        self.container_id = None;

        Ok(())
    }

    // Face `orientation`, then move to the parent node on the shortest path.
    pub fn advance(&mut self, orientation: Orientation) {
        self.orientation = orientation;
        if let Some(parent) = self.get_current().get_pi() {
            self.current_node_position = parent;
        }
    }

    pub fn translate_container_to_node(&self, container_id: usize) -> usize {
        self.algo.get_graph().get_container_mapping()
            .iter()
            .find(|(_, containers)| containers.contains(&container_id))
            .map(|(storage_id, _)| *storage_id)
            .unwrap()
    }

    pub fn translate_discharge_to_node(&self, discharge: usize) -> usize {
        self.algo.get_graph().get_nodes()
            .iter()
            .find(|n| matches!(
                n.get_type(),
                NodeType::DispatchZone { id, crane }
                    if *id == discharge && *crane == self.carrier.get_assignment()
            ))
            .expect("dispatch zone not found")
            .get_node_id()

    }

    pub fn translate_storage_to_node(&self, storage: usize) -> usize {
        self.algo.get_graph().get_nodes()
            .iter()
            .find(|n| matches!(
                n.get_type(),
                NodeType::Storage { id } if *id == storage
            ))
            .expect("storage unit not found")
            .get_node_id()
    }

    pub fn solve(&mut self, destination_id: usize) {
        self.algo.solve(destination_id);
    }

    // TODO: can be run at the start of the program and be kept as a parameter
    pub fn get_waiting_node(&self) -> usize {
        let here = self.get_current().get_coords();

        self.algo.get_graph().get_nodes().iter()
            .filter(|n| matches!(n.get_type(), NodeType::WaitZone))
            .min_by_key(|n| {
                let c = n.get_coords();
                (c.get_x() - here.get_x()).abs() + (c.get_y() - here.get_y()).abs()
            })
            .expect("no waiting zone in graph")
            .get_node_id()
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

    pub fn get_absolute_distance(&self) -> i32 {
        let graph = self.algo.get_graph();
        let from = self.current_node_position;
        let to = graph.get_nodes()[from].get_pi().unwrap();
        let edge = graph.get_edge(to, from).unwrap();

        let orientation = *edge.get_orientation_source_wst_target();
        let (a, b) = (graph.get_nodes()[to].get_coords(), graph.get_nodes()[from].get_coords());

        if orientation == Orientation::East || orientation == Orientation::West {
            (a.get_x() - b.get_x()).abs()
        } else {
            (a.get_y() - b.get_y()).abs()
        }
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