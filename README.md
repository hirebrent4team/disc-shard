# disc-shard

A command-line tool for filtering, selecting, converting, and
summarizing CSV and JSON data. Rust, no unsafe code.

## Building it

```
cargo build --release
./target/release/discshard --help
```

## Commands

```
discshard csv2json input.csv > output.json
discshard json2csv input.json > output.csv

discshard select -f name,age input.csv
discshard select -f name,age -F json input.json

discshard filter --where "age>=30" input.csv
discshard filter --where "status=active" -F json input.json

discshard stats age input.csv
```

Input defaults to stdin, output to stdout, so commands pipe together:

```
cat input.csv | discshard filter --where "age>=30" | discshard select -f name
```

`-F/--format` controls whether select/filter/stats read and write CSV
or JSON (default csv). Conversion commands are always cross-format.

## Type handling

CSV cells are inferred as integer, float, boolean, or string on read
(empty cells become null). Converting to JSON keeps those types rather
than leaving everything as strings; converting back to CSV renders
them back to plain text. A CSV file assembled from heterogeneous JSON
records gets a header row that unions every field seen, in first-seen
order.

## Tests

```
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt -- --check
```

Every module has its own tests, including the file I/O boundary
(open_input/open_output against real temp files, not just the pure
functions) and CLI argument parsing (clap's try_parse_from, asserting
on the parsed values, not just that parsing didn't panic). Tests are
written to be falsifiable, not tautological: the CSV type-inference
tests assert exact values ("30" becomes the integer 30, not the string
"30"), the filter tests assert exact record counts after filtering,
and the conversion tests round-trip real files through csv2json and
back and check the data survived intact.

## Other projects in this portfolio

- [ratelimit](https://github.com/hirebrent4team/ratelimit) - Go. Rate limiting middleware library, token bucket and sliding window.
- [tinylink](https://github.com/hirebrent4team/tinylink) - Node/Express/SQLite. URL shortener REST API.
- [tinylink-web](https://github.com/hirebrent4team/tinylink-web) - React/TypeScript/Vite. Admin UI for the tinylink API.
- [k8s-terraform-demo](https://github.com/hirebrent4team/k8s-terraform-demo) - Terraform/Helm/Kubernetes. Terraform-managed Helm release, tested on an ephemeral cluster.
- [customer-churn-ml](https://github.com/hirebrent4team/customer-churn-ml) - Python/scikit-learn. Churn prediction pipeline with a reproducible train and predict CLI.
- [local-rag](https://github.com/hirebrent4team/local-rag) - Python. Retrieval-augmented generation pipeline that runs entirely offline.
