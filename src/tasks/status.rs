use core::fmt;

use serde::{Deserialize, Serialize};

use crate::error::TaskError;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status {
    New,
    Started,
    Completed,
    Canceled,
}

impl Status {
    pub fn transitions(&self) -> &[Self] {
        match self {
            Self::New => &[Self::Started, Self::Canceled],
            Self::Started => &[Self::Canceled, Self::Completed],
            _ => &[],
        }
    }

    pub fn can_progress(&self) -> bool {
        !self.transitions().is_empty()
    }
}

impl std::fmt::Display for Status {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let out = match self {
            Self::New => "New",
            Self::Started => "Started",
            Self::Completed => "Completed",
            Self::Canceled => "Canceled",
        };

        fmt::Display::fmt(out, f)
    }
}

impl TryFrom<&str> for Status {
    type Error = TaskError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let status = match value.trim().to_lowercase().as_str() {
            "new" => Status::New,
            "started" => Status::Started,
            "completed" => Status::Completed,
            "canceled" => Status::Canceled,
            _ => return Err(TaskError::InvalidUserInput(value.to_string())),
        };

        Ok(status)
    }
}
