mod globals;
mod data;
mod logic;

use data::reader::Reader;
use crate::logic::graph::graph_builder::GraphBuilder;

fn main() -> std::io::Result<()> {
    let mut reader = Reader::new();

    &mut reader.read_file("resources/toy.txt")?;

    let map = reader.get_map();
    let cranes = map.get_demands();

    for i in cranes.iter() {
        println!("{:?}", i);
    }

    let graph = GraphBuilder::new(map).build();
    graph.print();

    Ok(())
}
