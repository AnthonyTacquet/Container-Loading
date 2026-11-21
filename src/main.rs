mod globals;
mod data;
mod logic;

use data::reader::Reader;
use crate::data::writer::Writer;
use crate::globals::demands::operation::Operation;
use crate::globals::map::map::Map;
use crate::logic::graph::graph_builder_2::GraphBuilder2;
use crate::logic::processor::task_manager::TaskManager;

fn main() -> std::io::Result<()> {
    let mut reader = Reader::new();

    let instance = "normal_basic_00";
    &mut reader.read_file(format!("resources/{}.txt", instance))?;

    let map = reader.get_map();
    let mut graph = GraphBuilder2::new(map).build();

    graph.export_svg("graph.svg").unwrap();

    let mut writer = Writer::new(format!("solutions/{}_sol.txt", instance));

    for carrier in map.get_carriers() {
        let operations = get_operations(map, carrier.get_assignment());

        let mut task_manager = TaskManager::new(operations, &mut graph, carrier);

        task_manager.generate_tasks_and_process();
        writer.write_carrier(carrier.get_id(), task_manager.get_tasks())?;
    }

    Ok(())
}

fn get_operations(map: &Map, demand_id: usize) -> Vec<&Operation> {
    let mut operations = Vec::new();
    let demand = map.get_demands().get(demand_id).unwrap();

    let ships = demand.get_ships();

    for ship in ships.iter() {
        operations.extend(ship.get_operations().iter());
    }

    operations
}
