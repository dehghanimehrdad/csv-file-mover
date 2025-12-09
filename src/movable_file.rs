//! MovableFile trait and implementations
//! Defines the interface for files that can be moved or copied

use std::path::PathBuf;

/// Trait representing a file that can be moved or copied
/// Provides source and destination path information
pub trait MovableFile {
    /// Get the source path of the file
    fn source_path(&self) -> &PathBuf;
    
    /// Get the destination path of the file
    fn destination_path(&self) -> &PathBuf;
}

/// A concrete implementation of MovableFile
/// Stores source and destination paths for a file operation
#[derive(Debug, Clone)]
pub struct FileEntry {
    source: PathBuf,
    destination: PathBuf,
}

impl FileEntry {
    /// Creates a new FileEntry with source and destination paths
    pub fn new(
        source: PathBuf,
        destination: PathBuf,
    ) -> Self {
        Self {
            source,
            destination,
        }
    }
}

impl MovableFile for FileEntry {
    fn source_path(&self) -> &PathBuf {
        &self.source
    }
    
    fn destination_path(&self) -> &PathBuf {
        &self.destination
    }
}
