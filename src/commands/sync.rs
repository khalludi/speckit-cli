use anyhow::Result;

use crate::{config, git};

pub fn run(project: Option<String>) -> Result<()> {
    let cfg = config::Config::load()?;
    let (name, _) = cfg.resolve_project(project)?;
    let worktree = config::worktree_path(&name)?;

    if !git::has_remote(&worktree, "origin")? {
        println!("No 'origin' remote configured; nothing to sync.");
        return Ok(());
    }
    git::fetch(&worktree)?;
    git::merge_ff_only(&worktree)?;
    Ok(())
}
