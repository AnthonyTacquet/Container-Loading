use std::collections::{BTreeMap, BTreeSet};
use crate::logic::graph::collision::bubble::Bubble;
use crate::logic::graph::graph::Graph;
use crate::logic::graph::node::{Node, NodeType};

pub struct BubbleManager {
    mapping: BTreeMap<usize, Bubble>, // node owner of bubble
    locks: BTreeMap<usize, usize>, // node locked by carrier
    graph: Graph,
}

impl<'a> BubbleManager {
    pub fn new(graph: Graph) -> BubbleManager {
        BubbleManager {
            mapping: BTreeMap::new(),
            locks: BTreeMap::new(),
            graph,
        }
    }

    pub fn create_bubbles(&mut self) {
        // For each node determine find nodes that are too close together

        for node in self.graph.get_nodes() {
            let x = node.get_coords().get_x();
            let y = node.get_coords().get_y();

            let bubble_radius = match node.get_type() {
                NodeType::DispatchZone { .. } => 8,
                _ => 8
            };

            let sub_nodes = self.graph.get_nodes().iter()
                .filter(|n|
                            (n.get_coords().get_x() - x).abs() <= bubble_radius &&
                                (n.get_coords().get_y() - y).abs() <= bubble_radius
                )
                .map(|n| n.get_node_id())
                .collect::<Vec<usize>>();


            self.mapping.insert(node.get_node_id(), Bubble::new(node.get_node_id(), sub_nodes));
        }

    }

    pub fn try_and_lock_node(&mut self, node_id: usize, carrier_id: usize) -> bool {
        // Check if owner is locked
        if let Some(carrier) = self.locks.get(&node_id) {
            if *carrier != carrier_id {
                return false;
            }
        }

        // Check its subnodes
        for node in self.mapping.get(&node_id).unwrap().get_sub_nodes() {
            if let Some(carrier) = self.locks.get(&node) {
                if *carrier != carrier_id {
                    return false;
                }
            }
        }

        // Create a lock on the owner node
        self.locks.insert(node_id, carrier_id);

        true
    }

    pub fn can_lock_node(&self, node_id: usize, carrier_id: usize) -> bool {
        // Check if owner is locked
        if let Some(carrier) = self.locks.get(&node_id) {
            if *carrier != carrier_id {
                return false;
            }
        }

        // Check its subnodes
        for node in self.mapping.get(&node_id).unwrap().get_sub_nodes() {
            if let Some(carrier) = self.locks.get(&node) {
                if *carrier != carrier_id {
                    return false;
                }
            }
        }

        true
    }

    pub fn unlock_nodes(&mut self, carrier_id: usize) {
        let mut nodes = Vec::new();
        for entry in self.locks.iter() {
            if *entry.1 == carrier_id {
                nodes.push(entry.0.clone());
            }
        }

        for node in nodes {
            self.locks.remove(&node);
        }
    }

    pub fn blocked_nodes_for(&self, carrier_id: usize) -> BTreeSet<usize> {
        self.mapping.iter()
            .filter(|(_, bubble)|
                bubble.get_sub_nodes().iter()
                .any(|n|
                    self.locks.get(n).map_or(false, |c| *c != carrier_id)
                )
            )
            .map(|(id, _)| *id)
            .collect()
    }

    pub fn create_new_weighted_graph(&self, carrier_id: usize, current_node: usize) -> Graph {
        let mut new_graph = self.graph.clone();
        for blocked in self.blocked_nodes_for(carrier_id) {
            if blocked == current_node {
                continue;
            }
            for node2 in self.graph.get_adjacency(blocked) {
                new_graph.set_weight(blocked, *node2, i32::MAX);
            }
        }
        new_graph
    }

    pub fn get_current_locks(&self, carrier_id: usize) -> usize {
        let mut count = 0;
        for entry in self.locks.iter() {
            if *entry.1 == carrier_id {
                count += 1;
            }
        }

        count
    }
}