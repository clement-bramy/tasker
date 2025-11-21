use std::fmt::Display;
use std::io::{self, Write};

use crate::error::{Result, TaskError};
use crate::tasks::Task;

pub fn choose_one<T: Display + Clone>(question: &str, items: &[T]) -> Result<T> {
    println!("{}", question);
    enumerate_items(items);

    let choice = prompt("\n\nPlease choose one: ")?;
    let choice: usize = choice.parse()?;

    items.get(choice - 1).ok_or(TaskError::NotAnOption).cloned()
}

pub fn enumerate_items<T: Display>(items: &[T]) {
    for (idx, item) in items.iter().enumerate() {
        println!("\t{:>3}: {}", idx + 1, item);
    }
}

pub fn list_tasks(tasks: &[Task]) {
    if tasks.is_empty() {
        println!("No tasks added yet!");
        return;
    }

    for task in tasks {
        println!(
            "{:<36} [{:<9}] {:<25} {:<50}",
            task.id, task.status, task.title, task.description
        );
    }
}

pub fn prompt(question: &str) -> Result<String> {
    print!("{}", question);
    io::stdout().flush()?;

    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;

    Ok(answer.trim().to_string())
}

pub fn task_add_form() -> Result<(String, String)> {
    let title = keep_asking("Title: ")?;
    let description = keep_asking("Description: ")?;
    Ok((title, description))
}

fn keep_asking(question: &str) -> Result<String> {
    let mut answer = String::new();
    while answer.trim().is_empty() {
        answer = prompt(question)?;
    }

    Ok(answer)
}

pub fn task_update_form(task: &mut Task) -> Result<()> {
    let title = prompt(&format!("Title [{}]: ", task.title))?;
    if !title.is_empty() {
        task.title = title;
    }

    let description = prompt(&format!("Description [{:15}...]: ", task.description))?;
    if !description.is_empty() {
        task.description = description;
    }

    Ok(())
}
