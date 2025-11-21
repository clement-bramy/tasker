use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, Instant};

use serde_json::json;
use uuid::Uuid;

use crate::error::{Result, TaskError};
use crate::repository::Repository;
use crate::tasks::Task;

pub struct JsonFileRepository {
    path: PathBuf,
    tasks: HashMap<Uuid, Task>,
    file: Option<File>,
}

impl JsonFileRepository {
    pub fn new() -> Self {
        Self {
            path: Path::new(".tasker.json").to_path_buf(),
            tasks: HashMap::new(),
            file: None,
        }
    }
}

impl Drop for JsonFileRepository {
    fn drop(&mut self) {
        if let Some(file) = &self.file
            && let Err(error) = file.unlock()
        {
            eprintln!("Failed to release data file lock: {}", error);
        }
    }
}

impl Repository for JsonFileRepository {
    fn load(&mut self) -> Result<()> {
        if !self.path.exists() {
            init_tasker_file(self.path.clone())?;
        }

        let mut file = File::options().read(true).open(&self.path)?;
        acquire_file_lock(&file, Duration::from_secs(30))?;

        let mut data = String::new();
        let _ = file.read_to_string(&mut data)?;
        serde_json::from_str::<Vec<Task>>(&data)?
            .into_iter()
            .for_each(|task| self.upd(task));

        self.file = Some(file);

        Ok(())
    }

    fn save(&mut self) -> Result<()> {
        drop(self.file.take());

        let mut file = File::options()
            .truncate(true)
            .write(true)
            .open(&self.path)?;

        let data = serde_json::to_string(&self.all())?;
        file.write_all(data.as_bytes())?;
        file.flush()?;

        Ok(())
    }

    fn add(&mut self, title: &str, description: &str) -> Task {
        let task = Task::new(title, description);
        self.tasks.insert(task.id, task.clone());
        task
    }

    fn upd(&mut self, task: Task) {
        self.tasks.insert(task.id, task);
    }

    fn get(&self, key: &Uuid) -> Option<Task> {
        self.tasks.get(key).cloned()
    }

    fn del(&mut self, key: &Uuid) {
        self.tasks.remove(key);
    }

    fn all(&self) -> Vec<Task> {
        self.tasks.values().cloned().collect()
    }

    fn len(&self) -> usize {
        self.tasks.len()
    }
}

fn init_tasker_file(file: PathBuf) -> Result<()> {
    let data = serde_json::to_string(&json!([]))?;
    fs::write(&file, data)?;
    Ok(())
}

fn acquire_file_lock(file: &File, timeout: Duration) -> Result<()> {
    let mut warned = false;
    let now = Instant::now();
    while file.try_lock().is_err() {
        if !warned {
            eprintln!("Attempting to lock data file..");
            warned = true;
        }

        if now.elapsed() > timeout {
            return Err(TaskError::FileLockAcquisitionFailed(format!(
                "File data acquisition timed out after {:?}",
                timeout
            )));
        }

        sleep(Duration::from_millis(100));
    }

    Ok(())
}
