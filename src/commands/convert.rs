use std::path::PathBuf;

use anyhow::Result;

use super::{open_input, open_output};
use crate::record::{read_csv, read_json, write_csv, write_json};

pub fn csv_to_json(input: &Option<PathBuf>, output: &Option<PathBuf>) -> Result<()> {
    let records = read_csv(open_input(input)?)?;
    write_json(open_output(output)?, &records)?;
    Ok(())
}

pub fn json_to_csv(input: &Option<PathBuf>, output: &Option<PathBuf>) -> Result<()> {
    let records = read_json(open_input(input)?)?;
    write_csv(open_output(output)?, &records)?;
    Ok(())
}
