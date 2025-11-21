use clap::Parser;

use crate::cli::{
    Cli, Command::*, handle_add_task, handle_delete_task, handle_list_tasks, handle_progress_task,
    handle_update_task, handle_view_task,
};
use crate::error::Result;
use crate::repository::{JsonFileRepository, Repository};

mod cli;
mod error;
mod repository;
mod tasks;

fn main() {
    if let Err(error) = run() {
        eprintln!("{}", error);
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let args = Cli::parse();

    let mut repo = JsonFileRepository::new();
    repo.load()?;

    match args.command {
        Add => handle_add_task(&mut repo),
        List => handle_list_tasks(&repo),
        Update { id } => handle_update_task(&mut repo, id),
        Delete { id } => handle_delete_task(&mut repo, id),
        View => handle_view_task(&repo),
        Progress { id } => handle_progress_task(&mut repo, id),
    }
    .and_then(|_| repo.save())
}
