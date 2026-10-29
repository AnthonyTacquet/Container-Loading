use crate::globals::map::coordinate::Coordinate;
use crate::globals::map::discharge::Discharge;
use crate::globals::map::map::Map;
use crate::logic::graph::graph::Graph;
use crate::logic::graph::node::{Node, NodeType};
use std::collections::HashSet;

struct GraphBuilder {
    graph: Graph,
    map: Map,
}

impl GraphBuilder {
    fn new(map: Map) -> GraphBuilder {
        GraphBuilder { graph: Graph::new(), map }
    }

    fn create_nodes(&mut self) {
        let mut x_set: HashSet<i32> = HashSet::new();
        let mut y_set: HashSet<i32> = HashSet::new();

        // create the storage nodes
        let storages = self.map.get_storages();

        for storage in storages.iter() {
            // storage_unit dimensions 2x4
            let x_s = 2;
            let y_s = 4;

            let x = storage.get_coords().get_x() + (x_s / 2);
            let y = storage.get_coords().get_y() + (y_s / 2);

            let node_type = NodeType::Storage {
                id: storage.get_id(),
            };
            let node = Node::new(self.graph.get_new_node_id(), node_type, Coordinate::new(x, y));

            x_set.insert(x);
            self.graph.add_node(node);
        }

        // create the dispatch nodes
        let discharges: Vec<&Discharge> = self.map.get_cranes()
            .iter()
            .flat_map(|p| p.get_discharge_zones())
            .collect();

        for discharge in discharges {
            // discharge dimension is 4x2
            let x_s = 4;
            let y_s = 2;

            let x = discharge.get_coords().get_x() + (x_s / 2);
            let y = discharge.get_coords().get_y() + (y_s / 2);

            let node_type = NodeType::DispatchZone {
                id: discharge.get_id(),
            };
            let node = Node::new(self.graph.get_new_node_id(), node_type, Coordinate::new(x, y));

            y_set.insert(y);
            self.graph.add_node(node);
        }

        // create the crossing nodes
        for y in y_set.clone() {
            for x in x_set.clone() {
                let coords = Coordinate::new(x, y);

                let node_type = NodeType::Crossing;

                let node = Node::new(self.graph.get_new_node_id(), node_type, coords);

                self.graph.add_node(node);
            }
        }
    }

    fn create_edges(&mut self) {
        let nodes = self.graph.get_nodes();
        let mut pairs = Vec::new();

        // create edges between the storage unit nodes
        let storages: Vec<&&Node> = nodes
            .iter()
            .filter(|x| matches!(x.get_type(), &NodeType::Storage {..}))
            .collect();

        let crossings: Vec<&&Node> = nodes
            .iter()
            .filter(|x| matches!(x.get_type(), &NodeType::Crossing {..}))
            .collect();

        let mut tabu: Vec<i32> = Vec::new();

        for storage in &storages {
            if !tabu.iter().any(|x| *x == storage.get_node_id()) {
                let mut row: Vec<&&&Node> = storages
                    .iter()
                    .filter(|x| storage.get_coords().get_x() == x.get_coords().get_x())
                    .collect();

                let mut cross: Vec<&&&Node> = crossings
                    .iter()
                    .filter(|x| storage.get_coords().get_x() == x.get_coords().get_x())
                    .collect();

                row.sort_by(|a, b| b.get_coords().get_y().cmp(&a.get_coords().get_y())); // descending

                // Create all pairs, and add each node to tabu list
                tabu.push(row[0].get_node_id());
                for i in 1..row.len() {
                    // add node to tabu list
                    tabu.push(row[i].get_node_id());

                    pairs.push((row[i - 1].get_node_id(), row[i].get_node_id()));
                }

                // Todo: Last node should be connected to crossing on the same x value
                // Todo: Fix crossing for all crossings with same x value, now we assume only one crossing per x value
                pairs.push((row[row.len() - 1].get_node_id(), cross[0].get_node_id()));
            }
        }

        // add the pairs to the graph

        // create edge between the lowest storage nodes and the crossing

        // create edge between the discharge nodes

        // create edge between the
    }

    pub fn build(&mut self) -> &Graph {
        &self.graph
    }
}