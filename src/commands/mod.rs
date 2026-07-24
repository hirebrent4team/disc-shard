pub mod convert;
pub mod filter;
pub mod select;
pub mod stats;

use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::path::PathBuf;

use anyhow::{Context, Result};

use crate::record::Record;

#[derive(Copy, Clone, Debug, clap::ValueEnum)]
pub enum Format {
    Csv,
    Json,
}

pub fn open_input(path: &Option<PathBuf>) -> Result<Box<dyn BufRead>> {
    match path {
        Some(p) => {
            let file = File::open(p).with_context(|| format!("failed to open {}", p.display()))?;
            Ok(Box::new(BufReader::new(file)))
        }
        None => Ok(Box::new(BufReader::new(io::stdin()))),
    }
}

pub fn open_output(path: &Option<PathBuf>) -> Result<Box<dyn Write>> {
    match path {
        Some(p) => {
            let file =
                File::create(p).with_context(|| format!("failed to create {}", p.display()))?;
            Ok(Box::new(file))
        }
        None => Ok(Box::new(io::stdout())),
    }
}

pub fn read_records(format: Format, reader: Box<dyn BufRead>) -> io::Result<Vec<Record>> {
    match format {
        Format::Csv => crate::record::read_csv(reader),
        Format::Json => crate::record::read_json(reader),
    }
}

pub fn write_records(format: Format, writer: Box<dyn Write>, records: &[Record]) -> io::Result<()> {
    match format {
        Format::Csv => crate::record::write_csv(writer, records),
        Format::Json => crate::record::write_json(writer, records),
    }
}
