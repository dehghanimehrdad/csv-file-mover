//! File filter utility
//! Filters and copies/moves files based on CSV data

mod argument_parser;
mod csv_reader;
mod movable_file;
mod file_reader;
mod file_operations;

use std::time::Instant;
use csv_reader::{CsvFileReader, FilterCriteria};
use file_reader::FileReader;
use file_operations::{copy_file, move_file};

fn main() {
    let start_time = Instant::now();

    let arg_matches = argument_parser::parse_args();
    
    let csv_filepath = arg_matches
        .get_one::<String>("csv_file")
        .expect("Is required");
    
    let src_folder = arg_matches
        .get_one::<String>("src_folder")
        .expect("Is required");

    let dst_folder = arg_matches
        .get_one::<String>("dst_folder")
        .expect("Is required");

    let csv_column = arg_matches
        .get_one::<String>("csv_column")
        .expect("Is required");

    let criteria_column = arg_matches
        .get_one::<String>("criteria_column");

    let column_value = arg_matches
        .get_one::<String>("column_value");

    let mode = arg_matches
        .get_one::<String>("mode")
        .expect("Has a default value");

    let separator = arg_matches
        .get_one::<String>("separator")
        .expect("Has a default value")
        .chars()
        .next()
        .expect("Separator must be at least one character");
    
    // Create filter criteria if column_value is provided
    // Use criteria_column if specified, otherwise fall back to csv_column
    let filter = column_value.map(|val| FilterCriteria {
        column_name: criteria_column.unwrap_or(csv_column).clone(),
        value: val.clone(),
    });

    // Create a CSV file reader with the specified separator
    let reader = CsvFileReader::new(
        csv_filepath.clone(),
        csv_column.clone(),
        filter,
        separator,
    );

    // Read file entries from the CSV using the reader trait
    match reader.read_entries(src_folder, dst_folder) {
        Ok(entries) => {
            println!("Found {} files to process:", entries.len());
            
            let mut success_count = 0;
            let mut error_count = 0;
            
            // Process each file entry
            for entry in &entries {
                let src_path = entry.source_path();
                let dst_path = entry.destination_path();
                
                // Skip if source file doesn't exist
                if !src_path.exists() {
                    eprintln!("Warning: Source file does not exist: {}", src_path.display());
                    error_count += 1;
                    continue;
                }
                
                // Copy or move the file based on mode
                let result = match mode.as_str() {
                    "move" => move_file(src_path, dst_path).map(|_| 0),
                    _ => copy_file(src_path, dst_path),
                };

                match result {
                    Ok(_) => {
                        let action = if mode == "move" { "Moved" } else { "Copied" };
                        println!("  ✓ {}: {} -> {}", action, src_path.display(), dst_path.display());
                        success_count += 1;
                    }
                    Err(e) => {
                        let action = if mode == "move" { "move" } else { "copy" };
                        eprintln!("  ✗ Failed to {} {}: {}", action, src_path.display(), e);
                        error_count += 1;
                    }
                }
            }
            
            // Print operation summary
            let elapsed = start_time.elapsed();
            println!("\n=== Summary ===");
            println!("Success: {}", success_count);
            println!("Errors: {}", error_count);
            println!("Total: {}", entries.len());
            println!("Processed in {:.2?}", elapsed);
        }
        Err(e) => {
            eprintln!("Error reading file entries: {}", e);
            std::process::exit(1);
        }
    }

}
