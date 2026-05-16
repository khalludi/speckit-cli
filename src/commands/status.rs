use anyhow::Result;

use crate::{config, git};

pub fn run(project: Option<String>) -> Result<()> {
    let cfg = config::Config::load()?;
    let (name, dir) = cfg.resolve_project(project)?;
    let worktree = config::worktree_path(&name)?;

    let branch = git::current_branch(&worktree)?;
    let porcelain = git::porcelain_status(&worktree)?;
    let dirty = !porcelain.is_empty();

    println!("project:  {}", name);
    println!("dir:      {}", dir.display());
    println!("worktree: {}", worktree.display());
    println!("branch:   {}", branch);
    println!("status:   {}", if dirty { "dirty" } else { "clean" });
    if dirty {
        for line in porcelain.lines() {
            println!("  {}", line);
        }
    }
    Ok(())
}
