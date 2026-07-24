use crate::record::Record;

pub fn select_fields(records: &[Record], fields: &[String]) -> Vec<Record> {
    records
        .iter()
        .map(|record| {
            let mut selected = Record::new();
            for field in fields {
                if let Some(value) = record.get(field) {
                    selected.insert(field.clone(), value.clone());
                }
            }
            selected
        })
        .collect()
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
    fn keeps_only_requested_fields_in_order() {
        let records = vec![record(&[("a", json!(1)), ("b", json!(2)), ("c", json!(3))])];

        let result = select_fields(&records, &["c".to_string(), "a".to_string()]);

        let keys: Vec<&String> = result[0].keys().collect();
        assert_eq!(keys, vec!["c", "a"]);
    }

    #[test]
    fn silently_skips_a_missing_field() {
        let records = vec![record(&[("a", json!(1))])];
        let result = select_fields(&records, &["a".to_string(), "missing".to_string()]);
        assert_eq!(result[0].len(), 1);
    }
}
