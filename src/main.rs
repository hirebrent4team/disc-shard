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
