use std::cmp::Reverse;
use std::collections::{BTreeSet, BinaryHeap};
use crate::logic::graph::graph::Graph;
use std::fmt;
use std::fmt::Formatter;

pub struct Dijkstra<'a> {
    s: Vec<usize>,
    q: BinaryHeap<Reverse<(i32, usize)>>,
    graph: &'a mut Graph,
}

impl<'a> Dijkstra<'a> {
    pub fn new(graph: &'a mut Graph) -> Dijkstra<'a> {
        Dijkstra {
            s: Vec::new(),
            q: BinaryHeap::new(),
            graph
        }
    }

    pub fn solve(&mut self, source: usize) {
        initialize_single_source(self.graph, source);
        self.s = Vec::new();
        for node in self.graph.get_nodes() {
            self.q.push(Reverse((
                node.get_distance(),
                node.get_node_id()
            )));
        }

        while let Some(Reverse((distance, u))) = self.q.pop() {
            if distance == i32::MAX {
                break;
            }

            self.s.push(u);

            // Changed to using adjacency list
            let ids: Vec<usize> = self.graph.get_adjacency(u).clone();
            for v in ids {
                relax(u, v, self.graph, &mut self.q);
            }
        }
    }

    pub fn get_graph(&self) -> &Graph {
        self.graph
    }

    pub fn set_graph(&self) -> &Graph {
        &self.graph
    }

    pub fn get_graph_mut(&mut self) -> &mut Graph {
        self.graph
    }
}


fn relax(u: usize, v: usize, graph: &mut Graph, q: &mut BinaryHeap<Reverse<(i32, usize)>>) {
    let u_d = graph.get_node(u).unwrap().get_distance();
    let v_d = graph.get_node(v).unwrap().get_distance();
    let weight = graph.get_weight(u, v);

    if u_d == i32::MAX {
        return;
    }

    let new_d = u_d.saturating_add(weight);

    if v_d > new_d {
        let v_node = graph.get_node_mut(v).unwrap();
        v_node.set_distance(new_d);
        v_node.set_pi(Some(u));

        q.push(Reverse((new_d, v)));
    }
}

fn initialize_single_source(graph: &mut Graph, source: usize) {
    for node in graph.get_nodes_mut() {
        if node.get_node_id() == source {
            node.set_distance(0);
        } else {
            node.set_distance(i32::MAX);
        }

        node.set_pi(None);
    }
}

impl fmt::Debug for Dijkstra<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for n in self.graph.get_nodes() {
            match n.get_pi() {
                Some(p) => writeln!(f, "Node: {}, Parent: {}", n.get_node_id(), p)?,
                None => writeln!(f, "Node: {}, Parent: none", n.get_node_id())?,
            }
        }
        Ok(())
    }
}