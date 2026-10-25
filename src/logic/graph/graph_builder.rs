use std::collections::HashSet;
use crate::globals::graph::node::{Node, NodeType};
use crate::globals::map::coordinate::Coordinate;
use crate::globals::map::discharge::Discharge;
use crate::globals::map::map::Map;
use crate::logic::graph::graph::Graph;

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

        // create edges between the storage unit nodes
        let mut storages: Vec<&&Node> = nodes
            .iter()
            .filter(|x| matches!(x.get_type(), &NodeType::Storage {..}))
            .collect();

        let mut tabu: Vec<i32> = Vec::new();

        for storage in &storages {
            if !tabu.iter().any(|x| *x == storage.get_node_id()) {
                let mut row: Vec<&&&Node> = storages
                    .iter()
                    .filter(|x| storage.get_coords().get_x() == x.get_coords().get_x())
                    .collect();



                row.sort_by(|a, b| b.get_coords().get_y().cmp(&a.get_coords().get_y())); // descending

                for i in row.iter() {
                    // add node to tabu list
                    tabu.push(i.get_node_id());

                    // create edges
                    // Todo: create edges between ordered nodes and for crossing on same x value as well
                }
            }
        }

        // create edge between the lowest storage nodes and the crossing

        // create edge between the discharge nodes

        // create edge between the
    }

    pub fn build(&mut self) -> &Graph {
        &self.graph
    }
}