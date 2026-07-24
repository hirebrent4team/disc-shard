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

/// Where input comes from, decided before anything is opened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InputSource {
    Stdin,
    File(PathBuf),
}

/// Pure choice of source, so the branch is testable without touching stdin.
pub fn input_source(path: &Option<PathBuf>) -> InputSource {
    match path {
        // An explicit path always wins.
        Some(p) => InputSource::File(p.clone()),
        None => InputSource::Stdin,
    }
}

pub fn open_input(path: &Option<PathBuf>) -> Result<Box<dyn BufRead>> {
    match input_source(path) {
        InputSource::File(p) => {
            let file = File::open(&p).with_context(|| format!("failed to open {}", p.display()))?;
            Ok(Box::new(BufReader::new(file)))
        }
        InputSource::Stdin => Ok(Box::new(BufReader::new(io::stdin()))),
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn no_path_selects_stdin() {
        assert_eq!(input_source(&None), InputSource::Stdin);
    }

    #[test]
    fn a_path_selects_that_file_and_keeps_it_intact() {
        let path = PathBuf::from("some/where/in.csv");
        assert_eq!(input_source(&Some(path.clone())), InputSource::File(path));
    }

    #[test]
    fn open_input_reads_the_given_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("in.csv");
        std::fs::write(&path, "a,b\n1,2\n").unwrap();

        let mut reader = open_input(&Some(path)).unwrap();
        let mut contents = String::new();
        reader.read_to_string(&mut contents).unwrap();
        assert_eq!(contents, "a,b\n1,2\n");
    }

    #[test]
    fn open_input_missing_file_gives_a_message_naming_the_path() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("does-not-exist.csv");

        let result = open_input(&Some(path.clone()));
        let Err(err) = result else {
            panic!("expected an error opening a missing file");
        };
        assert!(err.to_string().contains(&path.display().to_string()));
    }

    #[test]
    fn open_output_writes_to_the_given_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("out.csv");

        {
            let mut writer = open_output(&Some(path.clone())).unwrap();
            writer.write_all(b"hello").unwrap();
        }

        let contents = std::fs::read_to_string(&path).unwrap();
        assert_eq!(contents, "hello");
    }

    #[test]
    fn read_write_records_round_trip_through_both_formats() {
        let mut r = Record::new();
        r.insert(
            "name".to_string(),
            serde_json::Value::String("alice".to_string()),
        );
        let records = vec![r];
        let dir = tempfile::tempdir().unwrap();

        let csv_path = dir.path().join("out.csv");
        write_records(
            Format::Csv,
            Box::new(File::create(&csv_path).unwrap()),
            &records,
        )
        .unwrap();
        let read_back = read_records(
            Format::Csv,
            Box::new(BufReader::new(File::open(&csv_path).unwrap())),
        )
        .unwrap();
        assert_eq!(
            read_back[0]["name"],
            serde_json::Value::String("alice".to_string())
        );

        let json_path = dir.path().join("out.json");
        write_records(
            Format::Json,
            Box::new(File::create(&json_path).unwrap()),
            &records,
        )
        .unwrap();
        let read_back = read_records(
            Format::Json,
            Box::new(BufReader::new(File::open(&json_path).unwrap())),
        )
        .unwrap();
        assert_eq!(
            read_back[0]["name"],
            serde_json::Value::String("alice".to_string())
        );
    }
}
