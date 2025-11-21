use std::collections::HashMap;

use uuid::Uuid;

use crate::error::Result;
use crate::repository::Repository;
use crate::tasks::Task;

pub struct InMemoryRepository {
    inner: HashMap<Uuid, Task>,
}

impl InMemoryRepository {
    pub fn new() -> Self {
        Self {
            inner: HashMap::new(),
        }
    }
}

impl Repository for InMemoryRepository {
    fn add(&mut self, title: &str, description: &str) -> Task {
        let task = Task::new(title, description);
        self.upd(task.clone());
        task
    }
    fn upd(&mut self, task: Task) {
        self.inner.insert(task.id, task);
    }

    fn get(&self, key: &Uuid) -> Option<Task> {
        self.inner.get(key).cloned()
    }

    fn del(&mut self, key: &Uuid) {
        self.inner.remove(key);
    }

    fn all(&self) -> Vec<Task> {
        self.inner.values().cloned().collect()
    }

    fn len(&self) -> usize {
        self.inner.len()
    }

    fn load(&mut self) -> Result<()> {
        Ok(())
    }
    fn save(&mut self) -> Result<()> {
        Ok(())
    }
}
