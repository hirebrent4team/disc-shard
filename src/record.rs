use serde_json::{Map, Value};
use std::io::{self, BufRead, Write};

pub type Record = Map<String, Value>;

/// Guesses a JSON type for a raw CSV cell: integer, float, bool, or
/// falls back to string. Empty cells become null so round-tripping
/// through JSON and back to CSV doesn't turn missing data into "null".
fn infer_value(raw: &str) -> Value {
    if raw.is_empty() {
        return Value::Null; // empty cell, not "empty string"
    }
    if let Ok(i) = raw.parse::<i64>() {
        return Value::from(i);
    }
    if let Ok(f) = raw.parse::<f64>() {
        return Value::from(f);
    }
    match raw {
        "true" => Value::Bool(true),
        "false" => Value::Bool(false),
        _ => Value::String(raw.to_string()),
    }
}

fn value_to_cell(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        other => other.to_string(),
    }
}

pub fn read_csv<R: io::Read>(reader: R) -> io::Result<Vec<Record>> {
    let mut rdr = csv::Reader::from_reader(reader);
    let headers: Vec<String> = rdr
        .headers()
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?
        .iter()
        .map(|h| h.to_string())
        .collect();

    let mut records = Vec::new();
    for row in rdr.records() {
        let row = row.map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        let mut record = Record::new();
        for (header, cell) in headers.iter().zip(row.iter()) {
            record.insert(header.clone(), infer_value(cell));
        }
        records.push(record);
    }
    Ok(records)
}

pub fn write_csv<W: io::Write>(writer: W, records: &[Record]) -> io::Result<()> {
    let mut wtr = csv::Writer::from_writer(writer);

    let headers = collect_headers(records);
    wtr.write_record(&headers).map_err(io::Error::other)?;

    for record in records {
        let row: Vec<String> = headers
            .iter()
            .map(|h| record.get(h).map(value_to_cell).unwrap_or_default())
            .collect();
        wtr.write_record(&row).map_err(io::Error::other)?;
    }
    wtr.flush()
}

/// Column order is first-seen order across all records, so a CSV built
/// from heterogeneous JSON objects still gets a stable header row.
fn collect_headers(records: &[Record]) -> Vec<String> {
    let mut headers = Vec::new();
    for record in records {
        for key in record.keys() {
            if !headers.contains(key) {
                headers.push(key.clone());
            }
        }
    }
    headers
}

pub fn read_json<R: BufRead>(reader: R) -> io::Result<Vec<Record>> {
    let value: Value = serde_json::from_reader(reader)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

    match value {
        Value::Array(items) => items
            .into_iter()
            .map(|item| match item {
                Value::Object(obj) => Ok(obj),
                other => Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("expected an object in the array, got {other}"),
                )),
            })
            .collect(),
        Value::Object(obj) => Ok(vec![obj]),
        other => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("expected a JSON array or object at the top level, got {other}"),
        )),
    }
}

pub fn write_json<W: Write>(writer: W, records: &[Record]) -> io::Result<()> {
    serde_json::to_writer_pretty(writer, records).map_err(io::Error::other)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn infers_int_float_bool_and_string() {
        assert_eq!(infer_value("42"), Value::from(42));
        assert_eq!(infer_value("3.5"), Value::from(3.5));
        assert_eq!(infer_value("true"), Value::Bool(true));
        assert_eq!(infer_value("hello"), Value::String("hello".to_string()));
    }

    #[test]
    fn empty_cell_becomes_null() {
        assert_eq!(infer_value(""), Value::Null);
    }

    #[test]
    fn reads_csv_with_inferred_types() {
        let input = "name,age,active\nalice,30,true\nbob,25,false\n";
        let records = read_csv(input.as_bytes()).unwrap();
        assert_eq!(records.len(), 2);
        assert_eq!(records[0]["name"], Value::String("alice".to_string()));
        assert_eq!(records[0]["age"], Value::from(30));
        assert_eq!(records[0]["active"], Value::Bool(true));
    }

    #[test]
    fn csv_round_trips_through_json() {
        let input = "name,age\nalice,30\nbob,25\n";
        let records = read_csv(input.as_bytes()).unwrap();

        let mut json_buf = Vec::new();
        write_json(&mut json_buf, &records).unwrap();

        let round_tripped = read_json(json_buf.as_slice()).unwrap();
        assert_eq!(round_tripped.len(), 2);
        assert_eq!(round_tripped[0]["name"], Value::String("alice".to_string()));
        assert_eq!(round_tripped[0]["age"], Value::from(30));
    }

    #[test]
    fn write_csv_unions_headers_across_heterogeneous_records() {
        let mut r1 = Record::new();
        r1.insert("a".to_string(), Value::from(1));
        let mut r2 = Record::new();
        r2.insert("b".to_string(), Value::from(2));

        let mut buf = Vec::new();
        write_csv(&mut buf, &[r1, r2]).unwrap();
        let out = String::from_utf8(buf).unwrap();

        assert!(out.starts_with("a,b\n"));
    }

    #[test]
    fn read_json_rejects_a_non_object_array_item() {
        let input = b"[1, 2, 3]";
        let err = read_json(input.as_slice()).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
    }
}
