//! Command line argument parser
//! Defines and parses all CLI arguments for the utility

use clap::{Arg, ArgMatches, Command};

/// Parse command line arguments for the file filter utility
pub fn parse_args() -> ArgMatches {
    // Source folder where files are located
    let input_src_folder_arg = Arg::new("src_folder")
        .short('s')
        .long("source-folder")
        .value_name("PATH")
        .required(true);

    // Destination folder where files will be copied/moved
    let input_dst_folder_arg = Arg::new("dst_folder")
        .short('d')
        .long("destination-folder")
        .value_name("PATH")
        .required(true);

    // CSV file containing the list of files to process
    let csv_file_arg = Arg::new("csv_file")
        .short('f')
        .long("file")
        .value_name("FILE")
        .required(true);
    
    // CSV column name containing file paths
    let csv_column = Arg::new("csv_column")
        .short('c')
        .long("column")
        .value_name("COLUMN")
        .required(true);

    // CSV column name for filtering criteria
    let criteria_column = Arg::new("criteria_column")
        .long("criteria-column")
        .value_name("COLUMN")
        .required(false)
        .help("Column to use for filtering (if different from file path column)");

    // Optional filter value for filtering rows
    let column_value = Arg::new("column_value")
        .short('v')
        .long("value")
        .value_name("VALUE")
        .required(false);

    // Mode of operation: copy or move files
    let mode_arg = Arg::new("mode")
        .short('m')
        .long("mode")
        .value_name("MODE")
        .required(false)
        .default_value("copy")
        .value_parser(["copy", "move"])
        .help("Operation mode: copy or move files");

    // CSV separator character
    let separator_arg = Arg::new("separator")
        .long("separator")
        .value_name("CHAR")
        .required(false)
        .default_value(",")
        .help("CSV separator character");

    Command::new("File filter utility")
        .version("1.0")
        .about("This utility filters files based on specified criteria from a CSV file.")
        .arg(input_src_folder_arg)
        .arg(input_dst_folder_arg)
        .arg(csv_file_arg)
        .arg(csv_column)
        .arg(criteria_column)
        .arg(column_value)
        .arg(mode_arg)
        .arg(separator_arg)
        .get_matches()
}
