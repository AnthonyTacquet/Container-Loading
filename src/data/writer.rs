use std::fs::File;
use std::io;
use std::io::{BufWriter, Write};
use crate::logic::processor::task::{Task};

pub struct Writer {
    writer: BufWriter<File>,
}

impl Writer {
    pub fn new(file_name: String) -> Writer {
        let file = File::create(file_name).unwrap();

        Writer {
            writer: BufWriter::new(file),
        }
    }

    pub fn write_carrier(&mut self, carrier_id: usize, tasks: &Vec<Task>) -> io::Result<()> {
        writeln!(self.writer, "carrier {}", carrier_id)?;

        for task in tasks {
            writeln!(self.writer, "{}", task.to_output_string())?;
        }
        Ok(())
    }
}