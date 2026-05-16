use anyhow::Result;

use crate::{config, git};

pub fn run(message: String, no_push: bool, project: Option<String>) -> Result<()> {
    let cfg = config::Config::load()?;
    let (name, _) = cfg.resolve_project(project)?;
    let worktree = config::worktree_path(&name)?;

    git::add_all(&worktree)?;
    if git::has_staged_changes(&worktree)? {
        git::commit(&worktree, &message)?;
    } else {
        println!("Nothing to commit.");
    }

    if no_push {
        return Ok(());
    }
    if git::has_remote(&worktree, "origin")? {
        git::push(&worktree)?;
    } else {
        println!("No 'origin' remote configured; skipping push.");
    }
    Ok(())
}
