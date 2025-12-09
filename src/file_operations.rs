//! File operation utilities for moving and copying files
//! Automatically creates parent directories as needed

use std::fs;
use std::path::Path;
use std::io;

/// Moves a file from source to destination path.
/// Creates all necessary parent directories in the destination path if they don't exist.
///
/// # Arguments
/// * `src` - The source file path
/// * `dst` - The destination file path
///
/// # Errors
/// Returns an error if:
/// - The destination path is invalid (no parent directory)
/// - Directory creation fails
/// - The file cannot be moved (permissions, source doesn't exist, etc.)
pub fn move_file(src: &Path, dst: &Path) -> Result<(), io::Error> {
    // Validate source exists
    if !src.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("Source file does not exist: {}", src.display())
        ));
    }

    // Get and create parent directory
    let parent = dst.parent().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("Invalid destination path (no parent directory): {}", dst.display())
        )
    })?;
    
    fs::create_dir_all(parent)?;
    
    // Move the file
    fs::rename(src, dst).map_err(|e| {
        io::Error::new(
            e.kind(),
            format!("Failed to move {} to {}: {}", src.display(), dst.display(), e)
        )
    })?;
    
    Ok(())
}

/// Copies a file from source to destination path.
/// Creates all necessary parent directories in the destination path if they don't exist.
///
/// # Arguments
/// * `src` - The source file path
/// * `dst` - The destination file path
///
/// # Returns
/// The number of bytes copied on success
///
/// # Errors
/// Returns an error if:
/// - The destination path is invalid (no parent directory)
/// - Directory creation fails
/// - The file cannot be copied (permissions, source doesn't exist, etc.)
pub fn copy_file(src: &Path, dst: &Path) -> Result<u64, io::Error> {
    // Validate source exists
    if !src.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("Source file does not exist: {}", src.display())
        ));
    }

    // Get and create parent directory
    let parent = dst.parent().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("Invalid destination path (no parent directory): {}", dst.display())
        )
    })?;
    
    fs::create_dir_all(parent)?;
    
    // Copy the file
    fs::copy(src, dst).map_err(|e| {
        io::Error::new(
            e.kind(),
            format!("Failed to copy {} to {}: {}", src.display(), dst.display(), e)
        )
    })
}