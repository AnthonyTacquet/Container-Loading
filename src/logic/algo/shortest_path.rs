use std::collections::BTreeSet;
use crate::logic::graph::graph::Graph;

pub struct Dijkstra<'a> {
    s: Vec<usize>,
    q: BTreeSet<usize>,
    graph: &'a mut Graph,
}

impl<'a> Dijkstra<'a> {
    pub fn new(graph: &'a mut Graph) -> Dijkstra<'a> {
        Dijkstra {
            s: Vec::new(),
            q: BTreeSet::new(),
            graph
        }
    }

    pub fn solve(&mut self, source: usize) {
        initialize_single_source(self.graph, source);
        self.s = Vec::new();
        self.q = self.graph.get_nodes().iter().map(|x| x.get_node_id()).collect();

        while self.q.len() > 0 {
            let u = self.q.pop_first().unwrap().clone();
            self.s.push(u);

            let ids: Vec<usize> = self.graph.get_nodes().iter().map(|n| n.get_node_id()).collect();
            for v in ids {
                relax(u, v, self.graph);
            }
        }
    }

    pub fn get_graph(&self) -> &Graph {
        self.graph
    }
}

fn relax(u: usize, v: usize, graph: &mut Graph) {
    let u_d = graph.get_nodes()[u].get_distance();
    let v_d = graph.get_nodes()[v].get_distance();
    let weight = graph.get_weight(u, v);

    if u_d == i32::MAX {
        return;
    }

    let new_d = u_d.saturating_add(weight);

    if v_d > new_d {
        let v_node = graph.get_node_mut(v).unwrap();
        v_node.set_distance(new_d);
        v_node.set_pi(Some(u));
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