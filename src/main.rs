mod globals;
mod data;
mod logic;

use data::reader::Reader;
use crate::data::writer::Writer;
use crate::logic::graph::graph_builder::GraphBuilder;
use crate::logic::algo::shortest_path::Dijkstra;
use crate::logic::processor::task_manager::TaskManager;

fn main() -> std::io::Result<()> {
    let mut reader = Reader::new();

    &mut reader.read_file("resources/toy.txt")?;

    let map = reader.get_map();
    let cranes = map.get_demands();

    for i in cranes.iter() {
        println!("{:?}", i);
    }

    let mut graph = GraphBuilder::new(map).build();
    let mut spa = Dijkstra::new(&mut graph);

    let operations = map.get_demands()[0].get_ships()[0].get_operations();

    let mut task_manager = TaskManager::new(operations, &mut graph, map);
    task_manager.generate_tasks_and_process();
    println!("{:#?}", task_manager);

    let mut writer = Writer::new("test.txt");
    writer.write_carrier(0, task_manager.get_tasks())?;

    Ok(())
}
