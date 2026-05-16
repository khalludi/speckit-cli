use anyhow::{anyhow, Context, Result};

use crate::{config, git, validate};

pub fn run(name: String, remove_worktree: bool) -> Result<()> {
    validate::project_name(&name)?;
    let mut cfg = config::Config::load()?;
    let project_dir = cfg
        .projects
        .get(&name)
        .ok_or_else(|| anyhow!("project '{}' is not linked", name))?
        .clone();

    let specs = project_dir.join("specs");
    let worktree = config::worktree_path(&name)?;

    if let Ok(meta) = std::fs::symlink_metadata(&specs) {
        if meta.file_type().is_symlink() {
            let target = std::fs::read_link(&specs)?;
            let target_abs = if target.is_absolute() {
                target
            } else {
                project_dir.join(target)
            };
            let same =
                std::fs::canonicalize(&target_abs).ok() == std::fs::canonicalize(&worktree).ok();
            if same {
                std::fs::remove_file(&specs)
                    .with_context(|| format!("removing symlink {}", specs.display()))?;
            } else {
                eprintln!(
                    "warning: {} does not point to {}; leaving in place",
                    specs.display(),
                    worktree.display()
                );
            }
        } else {
            eprintln!(
                "warning: {} exists but is not a symlink; leaving in place",
                specs.display()
            );
        }
    }

    if remove_worktree && worktree.exists() {
        let bare = config::bare_repo_path()?;
        git::worktree_remove(&bare, &worktree)?;
    }

    cfg.projects.remove(&name);
    cfg.save()?;
    println!("Unlinked project '{}'", name);
    Ok(())
}
