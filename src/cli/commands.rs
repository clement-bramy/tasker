use uuid::Uuid;

use crate::cli::tui::{choose_one, list_tasks, task_add_form, task_update_form};
use crate::error::{Result, TaskError};
use crate::repository::Repository;
use crate::tasks::Task;

pub fn handle_list_tasks(repo: &impl Repository) -> Result<()> {
    list_tasks(&repo.all());

    Ok(())
}

pub fn handle_update_task(repo: &mut impl Repository, id: Option<Uuid>) -> Result<()> {
    let mut task = retrieve_or_ask_task(repo, id)?;
    task_update_form(&mut task)?;
    repo.upd(task);
    list_tasks(&repo.all());

    Ok(())
}

pub fn handle_delete_task(repo: &mut impl Repository, id: Option<Uuid>) -> Result<()> {
    let task = retrieve_or_ask_task(repo, id)?;
    repo.del(&task.id);
    list_tasks(&repo.all());

    Ok(())
}

pub fn handle_add_task(repo: &mut impl Repository) -> Result<()> {
    let (title, description) = task_add_form()?;
    let task = repo.add(&title, &description);
    println!("Added task: {}", task.title);
    list_tasks(&repo.all());

    Ok(())
}

pub fn handle_view_task(repo: &impl Repository) -> Result<()> {
    let task = choose_one("Which task do you want to check?", &repo.all())?;
    println!("Task details:");
    println!("\t{:>12}: {}", "id", task.id);
    println!("\t{:>12}: {}", "title", task.title);
    println!("\t{:>12}: {}", "description", task.description);
    println!("\t{:>12}: {}", "status", task.status);

    Ok(())
}

pub fn handle_progress_task(repo: &mut impl Repository, id: Option<Uuid>) -> Result<()> {
    let mut task = match id {
        Some(id) => repo.get(&id).ok_or(TaskError::NotAnOption),
        None => {
            let progressable: Vec<Task> = repo
                .all()
                .iter()
                .filter(|task| task.status.can_progress())
                .cloned()
                .collect();

            choose_one("which task do you want to progress? ", &progressable)
        }
    }?;

    let status = choose_one("To which status? ", task.status.transitions())?;

    task.status = status;
    repo.upd(task);
    list_tasks(&repo.all());
    Ok(())
}

fn retrieve_or_ask_task(repo: &impl Repository, id: Option<Uuid>) -> Result<Task> {
    match id {
        Some(id) => repo.get(&id).ok_or(TaskError::NotAnOption),
        None => choose_one("Select a task to update: ", &repo.all()),
    }
}
