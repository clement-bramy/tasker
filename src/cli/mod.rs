use clap::{Parser, Subcommand};
use uuid::Uuid;

mod commands;
mod tui;

pub use commands::handle_add_task;
pub use commands::handle_delete_task;
pub use commands::handle_list_tasks;
pub use commands::handle_progress_task;
pub use commands::handle_update_task;
pub use commands::handle_view_task;

#[derive(Debug, Parser)]
#[command(version="0.1.0", about=None, long_about=None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    Add,
    List,
    View,
    Progress {
        #[arg(short, long)]
        id: Option<Uuid>,
    },
    Update {
        #[arg(short, long)]
        id: Option<Uuid>,
    },
    Delete {
        #[arg(short, long)]
        id: Option<Uuid>,
    },
}
