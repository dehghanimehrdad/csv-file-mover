//! FileReader trait definition
//! Provides an extensible interface for reading file entries from various sources

use crate::movable_file::MovableFile;
use std::error::Error;

/// Trait for reading file entries from different sources
/// Enables extensibility - implement this trait to support
/// different data sources (CSV, JSON, database, etc.)
pub trait FileReader {
    /// Reads file entries from the source
    /// 
    /// # Arguments
    /// * `source_folder` - The base folder where source files are located
    /// * `destination_folder` - The base folder where files should be moved to
    /// 
    /// # Returns
    /// A vector of boxed MovableFile trait objects
    fn read_entries(
        &self,
        source_folder: &str,
        destination_folder: &str,
    ) -> Result<Vec<Box<dyn MovableFile>>, Box<dyn Error>>;
}
