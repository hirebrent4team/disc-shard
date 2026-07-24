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
