// Put this next to graph.rs (e.g. src/logic/graph/graph_debug.rs) and add
//     mod graph_debug;
// to the parent mod.rs. It only uses public getters.
//
// Usage:  graph.export_svg("graph.svg").unwrap();   then open graph.svg in a browser.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs;

use crate::logic::graph::graph::Graph;
use crate::logic::graph::node::{Node, NodeType};

impl Graph {
    pub fn export_svg(&self, path: &str) -> std::io::Result<()> {
        const SCALE: f64 = 14.0; // pixels per map unit
        const MARGIN: f64 = 50.0;

        let nodes = self.get_nodes();
        if nodes.is_empty() {
            return fs::write(path, "<svg xmlns=\"http://www.w3.org/2000/svg\"/>");
        }

        let min_x = nodes.iter().map(|n| n.get_coords().get_x()).min().unwrap();
        let max_x = nodes.iter().map(|n| n.get_coords().get_x()).max().unwrap();
        let min_y = nodes.iter().map(|n| n.get_coords().get_y()).min().unwrap();
        let max_y = nodes.iter().map(|n| n.get_coords().get_y()).max().unwrap();

        // y is flipped so that a higher y is drawn higher up on screen
        let px = |x: i32| MARGIN + (x - min_x) as f64 * SCALE;
        let py = |y: i32| MARGIN + (max_y - y) as f64 * SCALE;

        let width = (max_x - min_x) as f64 * SCALE + 2.0 * MARGIN;
        let height = (max_y - min_y) as f64 * SCALE + 2.0 * MARGIN;

        // lookup by node id (ids don't have to equal vec index)
        let by_id: HashMap<usize, &Node> = nodes.iter().map(|n| (n.get_node_id(), n)).collect();

        // detect nodes sitting on the same coordinate
        let mut at: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
        for n in nodes {
            at.entry((n.get_coords().get_x(), n.get_coords().get_y()))
                .or_default()
                .push(n.get_node_id());
        }

        let mut svg = String::new();
        let _ = write!(
            svg,
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">\
             <rect width=\"100%\" height=\"100%\" fill=\"white\"/>\
             <style>text{{font:9px monospace}}</style>",
            w = width,
            h = height
        );

        // edges first, so nodes are drawn on top
        let mut missing = 0;
        for e in self.get_edges() {
            if e.get_weight() > 100 { continue; }
            let (s, t) = (e.get_source_node_id(), e.get_target_node_id());
            let (Some(a), Some(b)) = (by_id.get(&s), by_id.get(&t)) else {
                missing += 1;
                eprintln!("edge {s} -> {t} references a missing node");
                continue;
            };
            let (ax, ay) = (px(a.get_coords().get_x()), py(a.get_coords().get_y()));
            let (bx, by) = (px(b.get_coords().get_x()), py(b.get_coords().get_y()));
            let zero = ax == bx && ay == by;
            let diagonal = ax != bx && ay != by;
            // red = zero-length edge, orange = diagonal edge (should not happen), grey = normal
            let color = if zero { "red" } else if diagonal { "orange" } else { "#999" };
            let _ = write!(
                svg,
                "<line x1=\"{ax}\" y1=\"{ay}\" x2=\"{bx}\" y2=\"{by}\" stroke=\"{color}\" stroke-width=\"{}\">\
                 <title>{s} -> {t}, weight {}</title></line>",
                if zero || diagonal { 3 } else { 1 },
                e.get_weight()
            );
            if !zero {
                let _ = write!(
                    svg,
                    "<text x=\"{}\" y=\"{}\" fill=\"#666\" text-anchor=\"middle\">{}</text>",
                    (ax + bx) / 2.0,
                    (ay + by) / 2.0 - 2.0,
                    e.get_weight()
                );
            }
        }

        // nodes
        for n in nodes {
            let (x, y) = (n.get_coords().get_x(), n.get_coords().get_y());
            let (cx, cy) = (px(x), py(y));
            let color = match n.get_type() {
                NodeType::Storage { .. } => "#4a90d9",
                NodeType::DispatchZone { .. } => "#e67e22",
                NodeType::Crossing { .. } => "#555555",
                NodeType::WaitZone { .. } => "#2ecc71",
                #[allow(unreachable_patterns)]
                _ => "black",
            };
            let duplicate = at[&(x, y)].len() > 1;
            if duplicate {
                let _ = write!(
                    svg,
                    "<circle cx=\"{cx}\" cy=\"{cy}\" r=\"11\" fill=\"none\" stroke=\"red\" stroke-width=\"2\"/>"
                );
            }
            let _ = write!(
                svg,
                "<circle cx=\"{cx}\" cy=\"{cy}\" r=\"6\" fill=\"{color}\">\
                 <title>id {} | {} | ({x}, {y}){}</title></circle>\
                 <text x=\"{cx}\" y=\"{}\" text-anchor=\"middle\">{}</text>",
                n.get_node_id(),
                n.get_type(),
                if duplicate { format!(" | DUPLICATE with {:?}", at[&(x, y)]) } else { String::new() },
                cy - 9.0,
                n.get_node_id()
            );
        }

        // legend
        let legend = [
            ("#4a90d9", "Storage"),
            ("#e67e22", "DispatchZone"),
            ("#555555", "Crossing"),
            ("#2ecc71", "WaitZone"),
            ("red", "duplicate coords / zero-length edge"),
            ("orange", "diagonal edge"),
        ];
        for (i, (c, label)) in legend.iter().enumerate() {
            let y = 14.0 + i as f64 * 12.0;
            let _ = write!(
                svg,
                "<circle cx=\"10\" cy=\"{y}\" r=\"4\" fill=\"{c}\"/><text x=\"18\" y=\"{}\">{label}</text>",
                y + 3.0
            );
        }

        svg.push_str("</svg>");

        // summary on stdout
        let dups = at.values().filter(|v| v.len() > 1).count();
        println!(
            "graph: {} nodes, {} edges, {} duplicate coordinates, {} dangling edges -> {}",
            nodes.len(),
            self.get_edges().len(),
            dups,
            missing,
            path
        );

        fs::write(path, svg)
    }
}