use crate::globals::map::coordinate::Coordinate;
use crate::globals::map::discharge::Discharge;
use crate::globals::map::map::Map;
use crate::logic::graph::graph::Graph;
use crate::logic::graph::node::{Node, NodeType};
use std::collections::HashSet;
use crate::globals::orientation::Orientation;
use crate::logic::graph::edge::Edge;

pub struct GraphBuilder<'a> {
    graph: Graph,
    map: &'a Map,
}

impl<'a> GraphBuilder<'a> {
    pub fn new(map: &'a Map) -> GraphBuilder {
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

        let storages = self.map.get_storages();

        for storage in storages {
            for container in storage.get_containers() {
                self.add_container_to_storage(storage.get_id(), container.get_id())

            }
        }
    }

    fn add_container_to_storage(&mut self, storage_id: usize, container_id: usize) {
        self.graph.get_nodes()
            .into_iter()
            .find(|n| matches!(
                n.get_type(),
                NodeType::Storage { id } if *id == storage_id
            ))
            .expect("storage unit not found")
            .get_node_id();
        self.graph.add_container_to_storage(storage_id, container_id);
    }

    fn create_edges(&mut self) {
        let nodes = self.graph.get_nodes();
        let mut pairs = Vec::new();

        let storages: Vec<&&Node> = nodes
            .iter()
            .filter(|x| matches!(x.get_type(), &NodeType::Storage {..}))
            .collect();

        let crossings: Vec<&&Node> = nodes
            .iter()
            .filter(|x| matches!(x.get_type(), &NodeType::Crossing {..}))
            .collect();

        let dispatches: Vec<&&Node> = nodes
            .iter()
            .filter(|x| matches!(x.get_type(), &NodeType::DispatchZone {..}))
            .collect();

        let mut tabu: Vec<usize> = Vec::new();

        // create edges between the storage unit nodes, and also to crossings
        for storage in &storages {
            // Iterate over each distinct x value
            // Todo: Code can be better
            if !tabu.iter().any(|x| *x == storage.get_node_id()) {
                let mut row: Vec<&&&Node> = storages
                    .iter()
                    .filter(|x| storage.get_coords().get_x() == x.get_coords().get_x())
                    .collect();

                let mut cross: Vec<&&&Node> = crossings
                    .iter()
                    .filter(|x| storage.get_coords().get_x() == x.get_coords().get_x())
                    .collect();

                // Highest y coord first
                row.sort_by(|a, b| b.get_coords().get_y().cmp(&a.get_coords().get_y())); // descending
                cross.sort_by_key(|c| c.get_coords().get_y());

                // Create all pairs, and add each node to tabu list
                for w in row.windows(2) {
                    pairs.push((w[0].get_node_id(), w[1].get_node_id(), Orientation::North));
                }
                tabu.extend(row.iter().map(|n| n.get_node_id()));

                // We assume only one cross with x value is in the list
                // Todo: Last node should be connected to crossing on the same x value
                pairs.push((row[row.len() - 1].get_node_id(), cross[0].get_node_id(), Orientation::North));
            }
        }

        tabu = Vec::new();

        // create edge between the discharge nodes
        for dispatch in &dispatches {
            if !tabu.iter().any(|x| *x == dispatch.get_node_id()) {
                // Now we look at y coord instead of x coords
                let mut row: Vec<&&&Node> = dispatches
                    .iter()
                    .filter(|x| dispatch.get_coords().get_y() == x.get_coords().get_y())
                    .collect();

                let mut cross: Vec<&&&Node> = crossings
                    .iter()
                    .filter(|x| dispatch.get_coords().get_y() == x.get_coords().get_y())
                    .collect();

                row.append(&mut cross);
                row.sort_by(|a, b| a.get_coords().get_x().cmp(&b.get_coords().get_x())); // ascending

                for w in row.windows(2) {
                    pairs.push((w[0].get_node_id(), w[1].get_node_id(), Orientation::West));
                }
                tabu.extend(row.iter().map(|n| n.get_node_id()));

                /*
                // Lowest x coord first
                row.sort_by(|a, b| a.get_coords().get_x().cmp(&b.get_coords().get_x())); // ascending
                cross.sort_by(|a, b| a.get_coords().get_x().cmp(&b.get_coords().get_x())); // ascending

                // Create all pairs, and add each node to tabu list
                for w in row.windows(2) {
                    pairs.push((w[0].get_node_id(), w[1].get_node_id(), Orientation::West));
                }
                tabu.extend(row.iter().map(|n| n.get_node_id()));

                // We assume only one cross with y value is in the list
                pairs.push((cross[cross.len() - 1].get_node_id(), row[0].get_node_id(), Orientation::West));

                // Interconnect the crossings
                for w in cross.windows(2) {
                    pairs.push((w[0].get_node_id(), w[1].get_node_id(), Orientation::West));
                }
                 */
            }
        }

        // add the pairs to the graph
        for (from, to, orientation) in pairs {
            self.graph.add_edge(Edge::new(from, to, orientation, 1));
        }
    }

    pub fn build(mut self) -> Graph {
        self.create_nodes();
        self.create_edges();
        self.graph
    }
}