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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_to_json_converts_a_real_file() {
        let dir = tempfile::tempdir().unwrap();
        let input_path = dir.path().join("in.csv");
        let output_path = dir.path().join("out.json");
        std::fs::write(&input_path, "name,age\nalice,30\n").unwrap();

        csv_to_json(&Some(input_path), &Some(output_path.clone())).unwrap();

        let output = std::fs::read_to_string(&output_path).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(parsed[0]["name"], "alice");
        assert_eq!(parsed[0]["age"], 30);
    }

    #[test]
    fn json_to_csv_converts_a_real_file() {
        let dir = tempfile::tempdir().unwrap();
        let input_path = dir.path().join("in.json");
        let output_path = dir.path().join("out.csv");
        std::fs::write(&input_path, r#"[{"name": "bob", "age": 25}]"#).unwrap();

        json_to_csv(&Some(input_path), &Some(output_path.clone())).unwrap();

        let output = std::fs::read_to_string(&output_path).unwrap();
        assert!(output.contains("name,age") || output.contains("age,name"));
        assert!(output.contains("bob"));
        assert!(output.contains("25"));
    }

    #[test]
    fn csv_to_json_on_a_missing_input_file_errors_with_the_path() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("nope.csv");
        let output_path = dir.path().join("out.json");

        let err = csv_to_json(&Some(missing.clone()), &Some(output_path)).unwrap_err();
        assert!(err.to_string().contains(&missing.display().to_string()));
    }

    #[test]
    fn round_trip_csv_to_json_and_back_preserves_data() {
        let dir = tempfile::tempdir().unwrap();
        let csv_path = dir.path().join("a.csv");
        let json_path = dir.path().join("b.json");
        let csv_path2 = dir.path().join("c.csv");
        std::fs::write(&csv_path, "name,age\ncarol,40\n").unwrap();

        csv_to_json(&Some(csv_path), &Some(json_path.clone())).unwrap();
        json_to_csv(&Some(json_path), &Some(csv_path2.clone())).unwrap();

        let final_csv = std::fs::read_to_string(&csv_path2).unwrap();
        assert!(final_csv.contains("carol"));
        assert!(final_csv.contains("40"));
    }
}
