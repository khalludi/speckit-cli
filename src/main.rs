mod commands;
mod config;
mod git;
mod validate;

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "speckit-cli",
    about = "Manage spec-kit specs across projects via a shared git repo",
    version
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Initialize the shared spec repo at $SPECKIT_HOME/.repo (one-time).
    Init {
        /// URL of an existing spec repo. If omitted, an empty bare repo is created.
        url: Option<String>,
    },
    /// Link a project: create the worktree, symlink `specs/`, and update `.gitignore`.
    Link {
        /// Project name (becomes the branch name in the shared repo).
        name: String,
        /// Project directory (defaults to the current working directory).
        #[arg(long)]
        dir: Option<PathBuf>,
    },
    /// Remove the `specs/` symlink for a project. Optionally remove the worktree too.
    Unlink {
        /// Project name.
        name: String,
        /// Also remove the git worktree at $SPECKIT_HOME/<name>.
        #[arg(long)]
        remove_worktree: bool,
    },
    /// `git add -A` + commit + push inside the project's worktree.
    Save {
        /// Commit message.
        #[arg(short, long)]
        message: String,
        /// Skip the push step.
        #[arg(long)]
        no_push: bool,
        /// Project name (auto-detected from cwd if omitted).
        #[arg(long)]
        project: Option<String>,
    },
    /// `git fetch` + `git merge --ff-only` inside the project's worktree.
    Sync {
        #[arg(long)]
        project: Option<String>,
    },
    /// Show branch, worktree path, and dirty state for a project.
    Status {
        #[arg(long)]
        project: Option<String>,
    },
    /// List every linked project.
    List,
    /// Print `export SPECIFY_FEATURE=…` and `export SPECKIT_HOME=…` for shell eval.
    Env {
        #[arg(long)]
        project: Option<String>,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Init { url } => commands::init::run(url),
        Cmd::Link { name, dir } => commands::link::run(name, dir),
        Cmd::Unlink {
            name,
            remove_worktree,
        } => commands::unlink::run(name, remove_worktree),
        Cmd::Save {
            message,
            no_push,
            project,
        } => commands::save::run(message, no_push, project),
        Cmd::Sync { project } => commands::sync::run(project),
        Cmd::Status { project } => commands::status::run(project),
        Cmd::List => commands::list::run(),
        Cmd::Env { project } => commands::env::run(project),
    }
}
