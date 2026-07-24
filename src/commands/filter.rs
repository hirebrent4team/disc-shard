use serde_json::Value;

use crate::record::Record;

#[derive(Debug, PartialEq)]
enum Op {
    Eq,
    Ne,
    Gt,
    Ge,
    Lt,
    Le,
}

#[derive(Debug)]
pub struct Condition {
    field: String,
    op: Op,
    value: String,
}

/// Parses a filter expression like "age>=30" or "status=active". Operators
/// are checked longest-first so ">=" isn't misread as ">" followed by "=".
pub fn parse_condition(expr: &str) -> Result<Condition, String> {
    // order matters here
    const OPS: &[(&str, Op)] = &[
        (">=", Op::Ge),
        ("<=", Op::Le),
        ("!=", Op::Ne),
        ("=", Op::Eq),
        (">", Op::Gt),
        ("<", Op::Lt),
    ];

    for (symbol, op) in OPS {
        if let Some(idx) = expr.find(symbol) {
            let field = expr[..idx].trim().to_string();
            let value = expr[idx + symbol.len()..].trim().to_string();
            if field.is_empty() {
                return Err(format!("no field name before '{symbol}' in {expr:?}"));
            }
            return Ok(Condition {
                field,
                op: match op {
                    Op::Eq => Op::Eq,
                    Op::Ne => Op::Ne,
                    Op::Gt => Op::Gt,
                    Op::Ge => Op::Ge,
                    Op::Lt => Op::Lt,
                    Op::Le => Op::Le,
                },
                value,
            });
        }
    }

    Err(format!(
        "no operator found in {expr:?}, expected one of =, !=, >, >=, <, <="
    ))
}

fn compare(value: &Value, op: &Op, target: &str) -> bool {
    // numeric compare if both sides parse, else string fallback
    if let (Some(a), Ok(b)) = (value.as_f64(), target.parse::<f64>()) {
        return match op {
            Op::Eq => a == b,
            Op::Ne => a != b,
            Op::Gt => a > b,
            Op::Ge => a >= b,
            Op::Lt => a < b,
            Op::Le => a <= b,
        };
    }

    let a = match value {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    };
    match op {
        Op::Eq => a == target,
        Op::Ne => a != target,
        Op::Gt => a.as_str() > target,
        Op::Ge => a.as_str() >= target,
        Op::Lt => a.as_str() < target,
        Op::Le => a.as_str() <= target,
    }
}

pub fn apply(records: &[Record], condition: &Condition) -> Vec<Record> {
    records
        .iter()
        .filter(|record| match record.get(&condition.field) {
            Some(value) => compare(value, &condition.op, &condition.value),
            None => false,
        })
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn record(pairs: &[(&str, Value)]) -> Record {
        let mut r = Record::new();
        for (k, v) in pairs {
            r.insert(k.to_string(), v.clone());
        }
        r
    }

    #[test]
    fn parses_each_operator() {
        assert!(matches!(parse_condition("a>=1").unwrap().op, Op::Ge));
        assert!(matches!(parse_condition("a<=1").unwrap().op, Op::Le));
        assert!(matches!(parse_condition("a!=1").unwrap().op, Op::Ne));
        assert!(matches!(parse_condition("a=1").unwrap().op, Op::Eq));
        assert!(matches!(parse_condition("a>1").unwrap().op, Op::Gt));
        assert!(matches!(parse_condition("a<1").unwrap().op, Op::Lt));
    }

    #[test]
    fn rejects_an_expression_with_no_operator() {
        assert!(parse_condition("just a field").is_err());
    }

    #[test]
    fn filters_numerically_when_both_sides_are_numbers() {
        let records = vec![
            record(&[("age", json!(20))]),
            record(&[("age", json!(30))]),
            record(&[("age", json!(40))]),
        ];
        let cond = parse_condition("age>=30").unwrap();
        let result = apply(&records, &cond);
        assert_eq!(result.len(), 2);
    }

    #[test]
    fn filters_by_string_equality() {
        let records = vec![
            record(&[("status", json!("active"))]),
            record(&[("status", json!("closed"))]),
        ];
        let cond = parse_condition("status=active").unwrap();
        let result = apply(&records, &cond);
        assert_eq!(result.len(), 1);
    }

    #[test]
    fn a_record_missing_the_field_never_matches() {
        let records = vec![record(&[("other", json!(1))])];
        let cond = parse_condition("age>=0").unwrap();
        assert_eq!(apply(&records, &cond).len(), 0);
    }
}
