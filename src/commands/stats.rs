use std::collections::HashSet;
use std::fmt;

use crate::record::Record;

pub struct Summary {
    pub field: String,
    pub count: usize,
    pub missing: usize,
    pub numeric: Option<NumericSummary>,
    pub distinct: usize,
}

pub struct NumericSummary {
    pub min: f64,
    pub max: f64,
    pub mean: f64,
}

pub fn summarize(records: &[Record], field: &str) -> Summary {
    let mut present = Vec::new();
    let mut missing = 0usize;
    let mut distinct = HashSet::new();

    for record in records {
        match record.get(field) {
            Some(value) if !value.is_null() => {
                present.push(value.clone());
                distinct.insert(value.to_string());
            }
            _ => missing += 1,
        }
    }

    let numbers: Vec<f64> = present.iter().filter_map(|v| v.as_f64()).collect();
    // only numeric if every value parsed, not just some
    let numeric = if !present.is_empty() && numbers.len() == present.len() {
        let min = numbers.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = numbers.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let mean = numbers.iter().sum::<f64>() / numbers.len() as f64;
        Some(NumericSummary { min, max, mean })
    } else {
        None
    };

    Summary {
        field: field.to_string(),
        count: present.len(),
        missing,
        numeric,
        distinct: distinct.len(),
    }
}

impl fmt::Display for Summary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "field:    {}", self.field)?;
        writeln!(f, "count:    {}", self.count)?;
        writeln!(f, "missing:  {}", self.missing)?;
        writeln!(f, "distinct: {}", self.distinct)?;
        if let Some(n) = &self.numeric {
            writeln!(f, "min:      {}", n.min)?;
            writeln!(f, "max:      {}", n.max)?;
            writeln!(f, "mean:     {}", n.mean)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn record(pairs: &[(&str, serde_json::Value)]) -> Record {
        let mut r = Record::new();
        for (k, v) in pairs {
            r.insert(k.to_string(), v.clone());
        }
        r
    }

    #[test]
    fn computes_numeric_summary() {
        let records = vec![
            record(&[("age", json!(10))]),
            record(&[("age", json!(20))]),
            record(&[("age", json!(30))]),
        ];
        let summary = summarize(&records, "age");
        let numeric = summary.numeric.expect("expected a numeric summary");
        assert_eq!(summary.count, 3);
        assert_eq!(numeric.min, 10.0);
        assert_eq!(numeric.max, 30.0);
        assert_eq!(numeric.mean, 20.0);
    }

    #[test]
    fn counts_missing_and_skips_them_in_count() {
        let records = vec![
            record(&[("age", json!(10))]),
            record(&[("other", json!(1))]),
        ];
        let summary = summarize(&records, "age");
        assert_eq!(summary.count, 1);
        assert_eq!(summary.missing, 1);
    }

    #[test]
    fn non_numeric_field_has_no_numeric_summary() {
        let records = vec![
            record(&[("name", json!("alice"))]),
            record(&[("name", json!("bob"))]),
        ];
        let summary = summarize(&records, "name");
        assert!(summary.numeric.is_none());
        assert_eq!(summary.distinct, 2);
    }
}
