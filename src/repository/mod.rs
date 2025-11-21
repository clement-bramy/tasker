#![allow(dead_code)]

use uuid::Uuid;

use crate::error::Result;
use crate::tasks::Task;

mod file_json;

#[cfg(test)]
mod memory;

pub use file_json::JsonFileRepository;

pub trait Repository {
    fn add(&mut self, title: &str, description: &str) -> Task;
    fn upd(&mut self, task: Task);
    fn get(&self, key: &Uuid) -> Option<Task>;
    fn del(&mut self, key: &Uuid);
    fn all(&self) -> Vec<Task>;
    fn len(&self) -> usize;

    fn load(&mut self) -> Result<()>;
    fn save(&mut self) -> Result<()>;
}
