use crate::globals::map::map::Map;

use std::fs::File;
use std::io::{self, BufRead, BufReader};

pub struct Reader {
    map: Map,
}

impl Reader {
    pub fn new() -> Reader {
        Reader { map: Map::new() }
    }

    pub fn read_file(&self, filename: &str) -> io::Result<()> {
        let mut file = File::open(filename)?;

        let reader = BufReader::new(file);

        for line in reader.lines() {
            let line = line?;
            println!("{}", line);
        }

        Ok(())
    }

    //fn get_map(&self) -> Map { }
}