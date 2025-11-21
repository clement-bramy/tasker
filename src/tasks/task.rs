use std::fmt::{self, Display};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{Result, TaskError};
use crate::tasks::Status;
use crate::tasks::Status::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub id: Uuid,
    pub title: String,
    pub description: String,
    pub status: Status,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
impl Task {
    pub fn new(title: &str, description: &str) -> Self {
        let now = Utc::now();

        Self {
            id: Uuid::now_v7(),
            title: title.to_string(),
            description: description.to_string(),
            status: Status::New,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn transition(&mut self, to: Status) -> Result<()> {
        match (self.status.clone(), to) {
            (New, Started) => self.status = Started,
            (New, Canceled) => self.status = Canceled,
            (Started, Completed) => self.status = Completed,
            (Started, Canceled) => self.status = Canceled,
            (from, to) => return Err(TaskError::InvalidTransition(from, to)),
        }

        self.updated_at = Utc::now();

        Ok(())
    }
}

impl Display for Task {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        fmt::Display::fmt(&self.title, f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create() {
        let task = Task::new("hello", "some description about my task");
        assert_eq!(task.title.as_str(), "hello");
        assert_eq!(task.description.as_str(), "some description about my task");
        assert_eq!(task.status, Status::New);
        assert_eq!(task.created_at, task.updated_at);
    }

    #[test]
    fn transition() {
        // path: new -> started -> coompleted
        let mut task = Task::new("hello", "world");
        assert!(task.transition(Started).is_ok());
        assert!(task.transition(Completed).is_ok());
        assert!(task.transition(New).is_err());
        assert!(task.transition(Completed).is_err());
        assert!(task.transition(Canceled).is_err());
        assert_ne!(task.created_at, task.updated_at);

        // path: new -> started -> canceled
        let mut task = Task::new("hello", "world");
        assert!(task.transition(Completed).is_err());
        assert!(task.transition(Started).is_ok());
        assert!(task.transition(Canceled).is_ok());
        assert_ne!(task.created_at, task.updated_at);

        // path: new -> canceled
        let mut task = Task::new("hello", "world");
        assert!(task.transition(Completed).is_err());
        assert!(task.transition(Canceled).is_ok());
        assert_ne!(task.created_at, task.updated_at);
    }
}
