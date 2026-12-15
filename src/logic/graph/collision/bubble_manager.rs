
use std::collections::{BTreeMap, BTreeSet};

use crate::globals::map::dispatch::Dispatch;
use crate::logic::graph::collision::bubble::Bubble;
use crate::logic::graph::graph::Graph;
use crate::logic::graph::node::Node;

const DISPATCH_OFFSET: i32 = 4;

pub struct BubbleManager {
    mapping: BTreeMap<usize, Bubble>,
    locks: BTreeMap<usize, usize>,
    dispatch_map: BTreeMap<usize, Option<usize>>,
    dispatches: Vec<Dispatch>,
    graph: Graph,
}

impl BubbleManager {
    pub fn new(graph: Graph, dispatches: Vec<Dispatch>) -> Self {
        let dispatch_map = dispatches
            .iter()
            .map(|dispatch| (dispatch.get_id(), None))
            .collect();

        Self {
            mapping: BTreeMap::new(),
            locks: BTreeMap::new(),
            dispatch_map,
            dispatches,
            graph,
        }
    }

    pub fn create_bubbles(&mut self) {
        self.mapping.clear();

        // A carrier is 4x8, so its corner sweeps a circle of radius sqrt(2^2+4^2)=4.47
        // when it turns. Two carriers collide only if their centers are within
        // 2*4.47 = 8.94 ~ 9 of each other. Use a circular bubble (Euclidean distance).
        let bubble_radius = 9;

        for node in self.graph.get_nodes() {
            let x = node.get_coords().get_x();
            let y = node.get_coords().get_y();

            let sub_nodes = self.graph
                .get_nodes()
                .iter()
                .filter(|other| {
                    let dx = other.get_coords().get_x() - x;
                    let dy = other.get_coords().get_y() - y;
                    dx * dx + dy * dy < bubble_radius * bubble_radius
                })
                .map(|other| other.get_node_id())
                .collect::<Vec<_>>();

            self.mapping.insert(
                node.get_node_id(),
                Bubble::new(node.get_node_id(), sub_nodes),
            );
        }
    }

    fn node_in_dispatch(&self, node: &Node, dispatch: &Dispatch) -> bool {
        let x = node.get_coords().get_x();
        let y = node.get_coords().get_y();

        dispatch.get_bl_coords().get_x() - DISPATCH_OFFSET <= x
            && dispatch.get_bl_coords().get_y() - DISPATCH_OFFSET <= y
            && dispatch.get_tr_coords().get_x() + DISPATCH_OFFSET >= x
            && dispatch.get_tr_coords().get_y() + DISPATCH_OFFSET >= y
    }

    fn dispatch_ids_for_node(&self, node: &Node) -> Vec<usize> {
        self.dispatches
            .iter()
            .filter(|dispatch| self.node_in_dispatch(node, dispatch))
            .map(|dispatch| dispatch.get_id())
            .collect()
    }

    fn nodes_in_bubble(&self, node_id: usize) -> BTreeSet<usize> {
        let mut nodes = BTreeSet::new();

        nodes.insert(node_id);

        if let Some(bubble) = self.mapping.get(&node_id) {
            nodes.extend(bubble.get_sub_nodes().iter().copied());
        }

        nodes
    }

    fn dispatches_in_bubble(&self, node_id: usize) -> BTreeSet<usize> {
        let mut dispatch_ids = BTreeSet::new();

        for bubble_node_id in self.nodes_in_bubble(node_id) {
            if let Some(node) = self.graph.get_node(bubble_node_id) {
                dispatch_ids.extend(self.dispatch_ids_for_node(node));
            }
        }

        dispatch_ids
    }

    pub fn can_lock_node(&self, node_id: usize, carrier_id: usize) -> bool {
        // Check all nodes covered by the bubble.
        for bubble_node_id in self.nodes_in_bubble(node_id) {
            if let Some(owner) = self.locks.get(&bubble_node_id) {
                if *owner != carrier_id {
                    return false;
                }
            }
        }

        // Check dispatch-zone ownership.
        for dispatch_id in self.dispatches_in_bubble(node_id) {
            if let Some(Some(owner)) = self.dispatch_map.get(&dispatch_id) {
                if *owner != carrier_id {
                    return false;
                }
            }
        }

        true
    }

    pub fn force_lock(&mut self, node_id: usize, carrier_id: usize) {
        self.locks.insert(node_id, carrier_id);
    }

    pub fn try_and_lock_node(&mut self, node_id: usize, carrier_id: usize) -> bool {
        // Validate everything before modifying anything.
        if !self.can_lock_node(node_id, carrier_id) {
            return false;
        }

        // Acquire all bubble locks.
        for bubble_node_id in self.nodes_in_bubble(node_id) {
            self.locks.insert(bubble_node_id, carrier_id);
        }

        // Acquire all dispatch zones covered by the bubble.
        for dispatch_id in self.dispatches_in_bubble(node_id) {
            self.dispatch_map.insert(dispatch_id, Some(carrier_id));
        }

        true
    }

    pub fn unlock_nodes(&mut self, carrier_id: usize, current_node: &Node) {
        // Release all bubble locks belonging to this carrier.
        self.locks.retain(|_, owner| *owner != carrier_id);

        // Release dispatch ownership only when outside the zone.
        for dispatch in &self.dispatches {
            let dispatch_id = dispatch.get_id();

            let in_zone = self.node_in_dispatch(current_node, dispatch);

            if !in_zone {
                if let Some(Some(owner)) = self.dispatch_map.get(&dispatch_id) {
                    if *owner == carrier_id {
                        self.dispatch_map.insert(dispatch_id, None);
                    }
                }
            }
        }
    }

    pub fn blocked_nodes_for(&self, carrier_id: usize) -> BTreeSet<usize> {
        self.mapping
            .iter()
            .filter(|(node_id, bubble)| {
                let mut nodes = bubble
                    .get_sub_nodes()
                    .iter()
                    .copied()
                    .collect::<BTreeSet<_>>();

                nodes.insert(**node_id);

                nodes.iter().any(|node_id| {
                    self.locks
                        .get(node_id)
                        .is_some_and(|owner| *owner != carrier_id)
                })
            })
            .map(|(node_id, _)| *node_id)
            .collect()
    }

    pub fn create_new_weighted_graph(&self, carrier_id: usize, current_node: usize) -> Graph {
        let mut new_graph = self.graph.clone();

        for blocked_node in self.blocked_nodes_for(carrier_id) {
            if blocked_node == current_node {
                continue;
            }

            for neighbour in self.graph.get_adjacency(blocked_node) {
                new_graph.set_weight(
                    blocked_node,
                    *neighbour,
                    i32::MAX,
                );
            }
        }

        new_graph
    }

    pub fn get_current_locks(&self, carrier_id: usize) -> usize {
        self.locks
            .values()
            .filter(|owner| **owner == carrier_id)
            .count()
    }
}
