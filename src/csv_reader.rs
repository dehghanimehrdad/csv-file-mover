//! CSV file reader implementation
//! Reads file paths from CSV and creates MovableFile entries

use csv::ReaderBuilder;
use std::error::Error;
use std::fs::File;
use std::path::PathBuf;
use crate::file_reader::FileReader;
use crate::movable_file::{MovableFile, FileEntry};

/// Represents a filter criteria for CSV data
#[derive(Debug, Clone)]
pub struct FilterCriteria {
    pub column_name: String,
    pub value: String,
}

/// CSV-based file reader that implements the FileReader trait
pub struct CsvFileReader {
    csv_path: String,
    file_path_column: String,
    filter: Option<FilterCriteria>,
    separator: u8,
}

impl CsvFileReader {
    /// Creates a new CsvFileReader
    /// 
    /// # Arguments
    /// * `csv_path` - Path to the CSV file
    /// * `file_path_column` - Column containing file paths
    /// * `filter` - Optional filter criteria
    /// * `separator` - CSV delimiter character (e.g., ',' or ';')
    pub fn new(csv_path: String, file_path_column: String, filter: Option<FilterCriteria>, separator: char) -> Self {
        Self {
            csv_path,
            file_path_column,
            filter,
            separator: separator as u8,
        }
    }
}

impl FileReader for CsvFileReader {
    fn read_entries(
        &self,
        source_folder: &str,
        destination_folder: &str,
    ) -> Result<Vec<Box<dyn MovableFile>>, Box<dyn Error>> {
        let file = File::open(&self.csv_path)?;
        let mut reader = ReaderBuilder::new()
            .has_headers(true)
            .delimiter(self.separator)
            .from_reader(file);

        // Read CSV headers
        let headers = reader.headers()?.clone();
        
        // Find the index of the column containing file paths
        let file_path_idx = headers
            .iter()
            .position(|h| h == self.file_path_column)
            .ok_or_else(|| format!("Column '{}' not found in CSV", self.file_path_column))?;

        // Find the index of the filter column if a filter is specified
        let filter_idx = if let Some(ref criteria) = self.filter {
            Some(
                headers
                    .iter()
                    .position(|h| h == criteria.column_name)
                    .ok_or_else(|| format!("Filter column '{}' not found in CSV", criteria.column_name))?,
            )
        } else {
            None
        };

        let mut entries: Vec<Box<dyn MovableFile>> = Vec::new();

        // Process each row in the CSV
        for result in reader.records() {
            let record = result?;

            // Check if row matches filter criteria
            let should_include = if let Some(ref criteria) = self.filter {
                filter_idx
                    .and_then(|idx| record.get(idx))
                    .map(|v| v == criteria.value)
                    .unwrap_or(false)
            } else {
                true
            };

            if should_include {
                if let Some(file_path) = record.get(file_path_idx) {
                    // Build source and destination paths
                    let source = PathBuf::from(source_folder).join(file_path);
                    let destination = PathBuf::from(destination_folder).join(file_path);
                    
                    entries.push(Box::new(FileEntry::new(source, destination)));
                }
            }
        }

        Ok(entries)
    }
}
