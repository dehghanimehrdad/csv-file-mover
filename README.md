# CSV File Mover

A command-line utility to copy/move files based on CSV data with optional filtering, written in Rust.

## Features

- Filter files based on CSV column values
- Copy or move files from source to destination folder
- Support for custom CSV separators
- Optional filtering by column criteria
- Fast and efficient file operations

## Installation

```bash
cargo build --release
```

## Usage

```bash
cargo run -- --source-folder <SOURCE> --destination-folder <DEST> --file <CSV_FILE> --column <COLUMN_NAME> [OPTIONS]
```

### Required Arguments

- `--source-folder` - Source directory containing files to process
- `--destination-folder` - Destination directory for filtered files
- `--file` - Path to CSV file containing file information
- `--column` - CSV column name containing file paths

### Optional Arguments

- `--mode` - Operation mode: `copy` (default) or `move`
- `--separator` - CSV separator character (default: `,`)
- `--criteria-column` - Column name to filter by
- `--column-value` - Value to filter for in criteria column

## Example

Copy files listed in a CSV file:

```bash
cargo run -- \
  --source-folder /path/to/source \
  --destination-folder /path/to/dest \
  --file data.csv \
  --column image_path
```

Move files with filtering:

```bash
cargo run -- \
  --source-folder /path/to/source \
  --destination-folder /path/to/dest \
  --file data.csv \
  --column image_path \
  --mode move \
  --criteria-column status \
  --column-value active
```

## License

MIT
