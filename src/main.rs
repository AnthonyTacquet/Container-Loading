mod globals;
mod data;
mod logic;

use data::reader::Reader;
use crate::data::writer::Writer;
use crate::globals::demands::operation::Operation;
use crate::globals::map::map::Map;
use crate::logic::graph::graph_builder::GraphBuilder;
use crate::logic::algo::shortest_path::Dijkstra;
use crate::logic::processor::task_manager::TaskManager;

fn main() -> std::io::Result<()> {
    let mut reader = Reader::new();

    let instance = "tiny_basic_00";
    &mut reader.read_file(format!("resources/{}.txt", instance))?;

    let map = reader.get_map();
    let cranes = get_operations(map);

    for i in cranes.iter() {
        println!("{:?}", i);
    }

    let mut graph = GraphBuilder::new(map).build();
    let mut spa = Dijkstra::new(&mut graph);

    let operations = get_operations(map);

    let mut task_manager = TaskManager::new(operations, &mut graph, map);
    task_manager.generate_tasks_and_process();
    println!("{:#?}", task_manager);

    let mut writer = Writer::new(format!("solutions/{}_sol.txt", instance));
    writer.write_carrier(0, task_manager.get_tasks())?;

    Ok(())
}

fn get_operations(map: &Map) -> Vec<&Operation> {

    let mut operations = Vec::new();
    let demands = map.get_demands();

    for demand in demands.iter() {
        let ships = demand.get_ships();

        for ship in ships.iter() {
            operations.extend(ship.get_operations().iter());
        }
    }

    operations
}
