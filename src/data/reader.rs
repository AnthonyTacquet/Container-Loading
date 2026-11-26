use crate::globals::map::map::Map;

use std::fs::File;
use std::io::{self, BufRead, BufReader};
use crate::data::parser::Parser;

pub struct Reader {
    map: Map,
}

impl Reader {
    pub fn new() -> Reader {
        Reader { map: Map::new() }
    }

    pub fn read_file(&mut self, filename: String) -> io::Result<()> {
        let file = File::open(filename)?;
        let reader = BufReader::new(file);
        let mut input: Vec<String> = Vec::new();

        // Get input and remove comments
        for line in reader.lines() {
            let line = line?;

            let without_comment = line.split('%').next().unwrap_or("").trim();

            if !without_comment.is_empty() {
                input.push(without_comment.to_string());
            }
        }

        // Todo: fix correct usage of Result<>
        self.analyse(&input).unwrap();

        Ok(())
    }

    fn analyse(&mut self, input: &[String]) -> Result<(), String> {
        // Initialize map
        let size: Vec<i32> = input[0]
            .split_whitespace()
            .map(|x| x.parse::<i32>().unwrap())
            .collect();

        self.map.set_size(size[0], size[1]);

        // TODO: can be done cleaner, iterates over lines that are processed elsewhere
        for i in 1..input.len() {
            match input[i].as_str() {
                "crane section" => {
                    Parser::crane_section(&mut self.map, Self::vec_splitter(i, &input));
                }
                "storage section" => {
                    Parser::storage_section(&mut self.map, Self::vec_splitter(i, &input));
                }
                "carrier section" => {
                    Parser::carrier_section(&mut self.map, Self::vec_splitter(i, &input));
                }
                "container section" => {
                    Parser::container_section(&mut self.map, Self::vec_splitter(i, &input))?;
                }
                "demand section" => {
                    // The data following the demand section does not contain information about the length of data
                    Parser::demand_section(&mut self.map, &input[i+2..])?;
                    break;
                }
                _ => {}
            }
        }
        Ok(())
    }

    // Returns only a vector containing actual data of a section
    // Todo maybe include split on whitespace -> 2D-vec? Removes dups in parser
    fn vec_splitter(line: usize, input: &[String]) -> &[String] {
        let length = input[line + 1].parse::<usize>().unwrap();
        &input[(line + 2)..(line + 2 + length)]
    }

    pub fn get_map(&self) -> &Map {
        &self.map
    }
    
    pub fn take_map(&mut self) -> Map {
        std::mem::replace(&mut self.map, Map::new())
    }
}