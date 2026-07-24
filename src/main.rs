mod commands;
mod record;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

use commands::{Format, open_input, open_output, read_records, write_records};

#[derive(Parser)]
#[command(
    name = "discshard",
    version,
    about = "Filter, select, convert, and summarize CSV and JSON"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Convert CSV to JSON
    Csv2json {
        input: Option<PathBuf>,
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Convert JSON to CSV
    Json2csv {
        input: Option<PathBuf>,
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Keep only the given comma-separated fields
    Select {
        #[arg(short, long, value_delimiter = ',')]
        fields: Vec<String>,
        #[arg(short = 'F', long, value_enum, default_value = "csv")]
        format: Format,
        input: Option<PathBuf>,
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Keep only records matching an expression, e.g. "age>=30" or "status=active"
    Filter {
        #[arg(long = "where")]
        expr: String,
        #[arg(short = 'F', long, value_enum, default_value = "csv")]
        format: Format,
        input: Option<PathBuf>,
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Print count, min, max, mean (numeric) or distinct count for a field
    Stats {
        field: String,
        #[arg(short = 'F', long, value_enum, default_value = "csv")]
        format: Format,
        input: Option<PathBuf>,
    },
}

fn run() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Csv2json { input, output } => {
            commands::convert::csv_to_json(&input, &output)?;
        }
        Command::Json2csv { input, output } => {
            commands::convert::json_to_csv(&input, &output)?;
        }
        Command::Select {
            fields,
            format,
            input,
            output,
        } => {
            let records = read_records(format, open_input(&input)?)?;
            let selected = commands::select::select_fields(&records, &fields);
            write_records(format, open_output(&output)?, &selected)?;
        }
        Command::Filter {
            expr,
            format,
            input,
            output,
        } => {
            let condition = commands::filter::parse_condition(&expr).map_err(anyhow::Error::msg)?;
            let records = read_records(format, open_input(&input)?)?;
            let filtered = commands::filter::apply(&records, &condition);
            write_records(format, open_output(&output)?, &filtered)?;
        }
        Command::Stats {
            field,
            format,
            input,
        } => {
            let records = read_records(format, open_input(&input)?)?;
            let summary = commands::stats::summarize(&records, &field);
            print!("{summary}");
        }
    }

    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err:#}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn select_defaults_to_csv_format() {
        let cli = Cli::try_parse_from(["discshard", "select", "-f", "a,b"]).unwrap();
        match cli.command {
            Command::Select { format, fields, .. } => {
                assert!(matches!(format, Format::Csv));
                assert_eq!(fields, vec!["a", "b"]);
            }
            _ => panic!("expected Select"),
        }
    }

    #[test]
    fn select_format_flag_overrides_the_default() {
        let cli = Cli::try_parse_from(["discshard", "select", "-f", "a", "-F", "json"]).unwrap();
        match cli.command {
            Command::Select { format, .. } => assert!(matches!(format, Format::Json)),
            _ => panic!("expected Select"),
        }
    }

    #[test]
    fn filter_requires_a_where_expression() {
        let result = Cli::try_parse_from(["discshard", "filter"]);
        assert!(result.is_err());
    }

    #[test]
    fn filter_parses_the_where_expression() {
        let cli = Cli::try_parse_from(["discshard", "filter", "--where", "age>=30"]).unwrap();
        match cli.command {
            Command::Filter { expr, .. } => assert_eq!(expr, "age>=30"),
            _ => panic!("expected Filter"),
        }
    }

    #[test]
    fn stats_requires_a_field_argument() {
        let result = Cli::try_parse_from(["discshard", "stats"]);
        assert!(result.is_err());
    }

    #[test]
    fn csv2json_accepts_optional_input_and_output() {
        let cli = Cli::try_parse_from(["discshard", "csv2json"]).unwrap();
        match cli.command {
            Command::Csv2json { input, output } => {
                assert!(input.is_none());
                assert!(output.is_none());
            }
            _ => panic!("expected Csv2json"),
        }

        let cli =
            Cli::try_parse_from(["discshard", "csv2json", "in.csv", "-o", "out.json"]).unwrap();
        match cli.command {
            Command::Csv2json { input, output } => {
                assert_eq!(input.unwrap().to_str().unwrap(), "in.csv");
                assert_eq!(output.unwrap().to_str().unwrap(), "out.json");
            }
            _ => panic!("expected Csv2json"),
        }
    }

    #[test]
    fn an_unknown_subcommand_is_rejected() {
        let result = Cli::try_parse_from(["discshard", "not-a-real-command"]);
        assert!(result.is_err());
    }
}
