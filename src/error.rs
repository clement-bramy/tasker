use std::io;
use std::num::ParseIntError;

use crate::tasks::Status;

pub type Result<T> = std::result::Result<T, TaskError>;

#[derive(Debug, thiserror::Error)]
pub enum TaskError {
    #[error("Cannot transitions from {0} -> {1}")]
    InvalidTransition(Status, Status),

    #[error("Internal Io Error: {0}")]
    IoError(#[from] io::Error),

    #[error("Failed to acquire data file lock: {0}")]
    FileLockAcquisitionFailed(String),

    #[error("Invalid selection: {0}")]
    InvalidSelection(#[from] ParseIntError),

    #[error("Invalid option selected")]
    NotAnOption,

    #[error("Invalid user input: {0}")]
    InvalidUserInput(String),

    #[error("Failed to load JSON file: {0}")]
    InvalidJsonContent(#[from] serde_json::Error),
}
