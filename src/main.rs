mod globals;
mod data;
mod logic;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use data::reader::Reader;
use data::writer::Writer;
use logic::graph::graph_builder::GraphBuilder;
use logic::graph::graph_translator::GraphTranslation;
use logic::processor::deman_pool::DemandPool;
use logic::processor::task_manager::TaskManager;

const RESOURCE_NAME: &str = "normal_medium_01";

fn run(name: &str) -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let input = root.join("resources").join(format!("{name}.txt"));
    let output_dir = root.join("solutions");
    let output = output_dir.join(format!("{name}_sol.txt"));

    // Read the problem
    let mut reader = Reader::new();
    reader.read_file(input.to_string_lossy().into_owned()).map_err(|e| format!("cannot read {input:?}: {e}"))?;

    let mut map = reader.take_map();

    // Build the graph (+ which containers stand in which storage)
    let mut builder = GraphBuilder::new(&map);
    let graph = builder.build();
    let container_mapping = builder.get_container_mapping().clone();

    graph.export_svg(root.join(format!("graph.svg")).to_string_lossy().into_owned().as_str()).unwrap();

    // The carriers are moved out of the map so they can be borrowed mutably
    let mut carriers = map.take_carriers();
    let mut dispatches = map.take_dispatches();

    let translation = GraphTranslation::new(&graph);

    // One demand pool per crane: all operations of all its ships, in order
    let mut demand_pools: BTreeMap<usize, DemandPool> = BTreeMap::new();
    for demand in map.get_demands() {
        let crane_id = demand.get_id();
        demand_pools.insert(crane_id, DemandPool::new(crane_id, demand.get_ships(), &translation));
    }

    let mut manager = TaskManager::new(&graph, carriers.iter_mut().collect(), demand_pools, container_mapping, dispatches);
    manager.generate_tasks_and_process()?;

    // Write the solution
    fs::create_dir_all(&output_dir).map_err(|e| e.to_string())?;
    let mut writer = Writer::new(output.to_string_lossy().into_owned());
    for (carrier_id, tasks) in manager.get_tasks() {
        writer.write_carrier(*carrier_id, tasks).map_err(|e| e.to_string())?;
    }

    println!("Wrote {}", output.display());
    Ok(())
}

fn main() {
    use std::time::Instant;
    let now = Instant::now();

    if let Err(e) = run(RESOURCE_NAME) {
        eprintln!("error: {e}");
        std::process::exit(1);
    }

    let elapsed = now.elapsed().as_secs_f32();
    println!("Elapsed: {:.3?}", elapsed);
}