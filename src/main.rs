mod globals;
mod data;
mod logic;

use data::reader::Reader;

fn main() -> std::io::Result<()> {
    let mut reader = Reader::new();

    &mut reader.read_file("resources/toy.txt")?;

    let map = reader.get_map();
    let cranes = map.get_demands();

    for i in cranes.iter() {
        println!("{:?}", i);
    }

    Ok(())
}
