use std::collections::{BTreeSet, HashMap, HashSet};
use std::hash::Hash;
use rand::fill;
use crate::globals::map::coordinate::Coordinate;
use crate::globals::map::discharge::Discharge;
use crate::globals::map::map::Map;
use crate::globals::orientation::Orientation;
use crate::logic::graph::edge::Edge;
use crate::logic::graph::graph::Graph;
use crate::logic::graph::node::{Node, NodeType};

pub struct GraphBuilder<'a> {
    graph: Graph,
    map: &'a Map,
    container_mapping: HashMap<usize, Vec<usize>>
}

impl<'a> GraphBuilder<'a> {
    pub fn new(map: &'a Map) -> GraphBuilder {
        GraphBuilder {
            graph: Graph::new(),
            map,
            container_mapping: HashMap::new()
        }
    }

    fn create_storage_nodes(&mut self) {
        let storages = self.map.get_storages();
        let w = 2;
        let h = 4;

        for storage in storages {
            let node_type = NodeType::Storage {
                id: storage.get_id(),
            };

            let x = storage.get_coords().get_x();
            let y = storage.get_coords().get_y();

            let new_id =self.graph.get_new_node_id();
            let coords = Coordinate::new(x + (w / 2), y + (h / 2));
            let new_node = Node::new(new_id, node_type, coords);
            self.graph.add_node(new_node);

            // Add containers to storage
            for container in storage.get_containers() {
                self.container_mapping.entry(new_id).or_default().push(container.get_id());
            }
        }
    }

    fn create_discharge_nodes(&mut self) {
        let cranes = self.map.get_cranes();
        let mut discharge_nodes: Vec<&Discharge> = Vec::new();

        for crane in cranes {
            let discharges = crane.get_discharge_zones();
            for discharge in discharges {
                discharge_nodes.push(discharge);
            }
        }

        let w = 4;
        let h = 2;

        for discharge in discharge_nodes {
            let node_type = NodeType::DispatchZone {
                id: discharge.get_id(),
                crane: discharge.get_crane(),
            };

            let x = discharge.get_coords().get_x();
            let y = discharge.get_coords().get_y();

            let new_id = self.graph.get_new_node_id();
            let coords = Coordinate::new(x + (w / 2), y + (h / 2));
            let new_node = Node::new(new_id, node_type, coords);
            self.graph.add_node(new_node);
        }
    }

    fn create_waiting_zones(&mut self) {
        let nodes = self.graph.get_nodes();
        let lowest_y = nodes.iter()
            .map(|node| node.get_coords().get_y())
            .min()
            .unwrap();

        let discrete_x: HashSet<i32> = nodes.iter()
            .filter(|node| !matches!(node.get_type(), NodeType::DispatchZone { .. }))
            .map(|node| node.get_coords().get_x())
            .collect();

        let waiting_distance = 12;

        if lowest_y - waiting_distance < 0 {
            let largest_x = nodes.iter()
                .map(|node| node.get_coords().get_x())
                .max_by_key(|x| *x).unwrap();
            let x = largest_x + waiting_distance;

            let node_type = NodeType::WaitZone;
            let new_id = self.graph.get_new_node_id();
            let coords = Coordinate::new(x, lowest_y);
            let new_node = Node::new(new_id, node_type, coords);
            self.graph.add_node(new_node);

            return;
        }

        for x in discrete_x {
            let y = lowest_y - waiting_distance;

            let node_type = NodeType::WaitZone;
            let new_id = self.graph.get_new_node_id();
            let coords = Coordinate::new(x, y);
            let new_node = Node::new(new_id, node_type, coords);
            self.graph.add_node(new_node);
        }
    }

    fn create_crossing(&mut self, x: i32, y: i32) {
        let node_type = NodeType::Crossing;
        let new_id = self.graph.get_new_node_id();
        let coords = Coordinate::new(x, y);
        let new_node = Node::new(new_id, node_type, coords);
        self.graph.add_node(new_node);
    }

    fn intermediate_x_crossings(x_coords: impl IntoIterator<Item = i32>, max_gap: i32, fill_step: i32) -> BTreeSet<i32> {
        let mut x_coords: BTreeSet<i32> = x_coords.into_iter().collect();
        x_coords.insert(x_coords.iter().min_by_key(|x| *x).unwrap() - fill_step);
        x_coords.insert(x_coords.iter().max_by_key(|x| *x).unwrap() + fill_step);

        let mut result = BTreeSet::new();

        let mut iter = x_coords.iter().copied();

        let Some(mut previous) = iter.next() else {
            return result;
        };

        result.insert(previous);

        for current in iter {
            let gap = current - previous;

            // Only fill gaps that are larger than the normal spacing.
            if gap > max_gap {
                let mut x = previous + fill_step;

                while x < current {
                    if x + fill_step > current {
                        break;
                    }
                    result.insert(x);
                    x += fill_step;
                }
            }

            // Always preserve the original coordinate.
            result.insert(current);
            previous = current;
        }

        result
    }

    fn intermediate_y_crossings(y_coords: impl IntoIterator<Item = i32>, max_gap: i32, fill_step: i32) -> BTreeSet<i32> {
        let y_coords: BTreeSet<i32> = y_coords.into_iter().collect();
        let mut result = BTreeSet::new();

        let mut iter = y_coords.iter().copied();

        let Some(mut previous) = iter.next() else {
            return result;
        };

        result.insert(previous);

        for current in iter {
            let gap = current - previous;

            // Only fill gaps that are larger than the normal spacing.
            if gap > max_gap {
                let mut y = previous + fill_step;

                while y < current {
                    if y + fill_step > current {
                        break;
                    }
                    result.insert(y);
                    y += fill_step;
                }
            }

            // Always preserve the original coordinate.
            //result.insert(current);
            previous = current;
        }

        // Subtra

        result
    }

    fn create_crossings(&mut self) {
        let nodes = self.graph.get_nodes();

        let y_coords = nodes.iter()
            .map(|node| node.get_coords().get_y())
            .collect::<Vec<_>>();

        let discrete_y = Self::intermediate_y_crossings(y_coords, 6, 6);

        let highest_y = nodes.iter()
            .map(|node| node.get_coords().get_y())
            .max()
            .unwrap();

        let x_coords: HashSet<i32> = nodes.iter()
            .filter(|node| !matches!(node.get_type(), NodeType::DispatchZone { .. }))
            .map(|node| node.get_coords().get_x())
            .collect();

        let discrete_x = Self::intermediate_x_crossings(x_coords, 6, 8);

        for x in discrete_x {
            // Create dispatch crossings

            // Create top crossings
            self.create_crossing(x, highest_y + 8);

            // Create intermediate crossings
            for y in discrete_y.iter() {
                self.create_crossing(x, *y);
            }
        }
    }


    fn create_nodes(&mut self) {
        self.create_discharge_nodes();
        self.create_storage_nodes();
        self.create_crossings();
        self.create_waiting_zones();
    }

    fn create_vertical_edges(&mut self) {
        let nodes = self.graph.get_nodes();

        let discrete_x: HashSet<i32> = nodes.iter()
            .filter(|node| !matches!(node.get_type(), NodeType::DispatchZone { .. }))
            .map(|node| node.get_coords().get_x())
            .collect();

        let mut edges: Vec<Edge> = Vec::new();

        for x in discrete_x {
            // Get all nodes with x as x coordinate
            let mut x_nodes: Vec<&Node> = nodes.iter()
                .filter(|node| node.get_coords().get_x() == x)
                .collect();

            // Sort descending y
            x_nodes.sort_by(|a, b| b.get_coords().get_y().cmp(&a.get_coords().get_y()));

            for w in x_nodes.windows(2) {
                let dis = (w[0].get_coords().get_y() - w[1].get_coords().get_y()).abs();
                let node_id_1 = w[0].get_node_id();
                let node_id_2 = w[1].get_node_id();
                let new_edge = Edge::new(node_id_1, node_id_2, Orientation::North, dis);
                edges.push(new_edge);
            }
        }

        for edge in edges {
            self.graph.add_edge(edge);
        }
    }

    fn create_horizontal_edges(&mut self) {
        let nodes = self.graph.get_nodes();

        let discrete_y: HashSet<i32> = nodes.iter()
            .filter(|node| !matches!(node.get_type(), NodeType::Storage { .. }))
            .map(|node| node.get_coords().get_y())
            .collect();

        let mut edges: Vec<Edge> = Vec::new();

        for y in discrete_y {
            // Get all nodes with y as y coordinate
            let mut y_nodes: Vec<&Node> = nodes.iter()
                .filter(|node| node.get_coords().get_y() == y)
                .collect();

            // Sort descending y
            y_nodes.sort_by(|a, b| b.get_coords().get_x().cmp(&a.get_coords().get_x()));

            for w in y_nodes.windows(2) {
                let dis = (w[0].get_coords().get_x() - w[1].get_coords().get_x()).abs();
                let node_id_1 = w[0].get_node_id();
                let node_id_2 = w[1].get_node_id();
                let new_edge = Edge::new(node_id_1, node_id_2, Orientation::East, dis);
                edges.push(new_edge);
            }
        }

        for edge in edges {
            self.graph.add_edge(edge);
        }
    }

    fn create_edges(&mut self) {
        self.create_vertical_edges();
        self.create_horizontal_edges();
    }

    pub fn build(&mut self) -> Graph {
        self.create_nodes();
        self.create_edges();
        self.graph.clone()
    }

    pub fn get_container_mapping(&self) -> &HashMap<usize, Vec<usize>> {
        &self.container_mapping
    }
}
