mod globals;
mod data;
mod logic;

use data::reader::Reader;

fn main() -> std::io::Result<()> {
    let reader = Reader::new();

    reader.read_file("resources/toy.txt")?;

    Ok(())
}
