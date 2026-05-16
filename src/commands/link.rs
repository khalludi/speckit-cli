use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};

use crate::{config, git, validate};

pub fn run(name: String, dir: Option<PathBuf>) -> Result<()> {
    validate::project_name(&name)?;

    let bare = config::bare_repo_path()?;
    if !bare.exists() {
        bail!("spec repo not initialized; run `speckit-cli init` first");
    }

    let project_dir = match dir {
        Some(d) => d,
        None => std::env::current_dir()?,
    };
    let project_dir = std::fs::canonicalize(&project_dir)
        .with_context(|| format!("resolving project dir {}", project_dir.display()))?;
    if !project_dir.is_dir() {
        bail!("{} is not a directory", project_dir.display());
    }

    let worktree = config::worktree_path(&name)?;
    if !worktree.exists() {
        if let Some(parent) = worktree.parent() {
            std::fs::create_dir_all(parent)?;
        }
        if !git::branch_exists(&bare, &name)? && !git::has_any_commits(&bare)? {
            // Empty bare repo: seed an initial commit on the new branch, then
            // add the worktree normally. This avoids needing git ≥ 2.42.
            git::seed_empty_branch(&bare, &name)?;
        }
        if git::branch_exists(&bare, &name)? {
            git::worktree_add_existing(&bare, &worktree, &name)?;
        } else {
            git::worktree_add_new_branch(&bare, &worktree, &name)?;
        }
    }

    let specs = project_dir.join("specs");
    create_or_check_symlink(&specs, &worktree)?;
    ensure_gitignore(&project_dir)?;

    let mut cfg = config::Config::load()?;
    cfg.projects.insert(name.clone(), project_dir.clone());
    cfg.save()?;

    println!(
        "Linked project '{}': {} -> {}",
        name,
        specs.display(),
        worktree.display()
    );
    Ok(())
}

fn create_or_check_symlink(link: &Path, target: &Path) -> Result<()> {
    use std::os::unix::fs::symlink;
    match std::fs::symlink_metadata(link) {
        Ok(meta) if meta.file_type().is_symlink() => {
            let existing = std::fs::read_link(link)?;
            let existing_abs = if existing.is_absolute() {
                existing
            } else {
                link.parent().unwrap_or(Path::new(".")).join(existing)
            };
            let canon_existing =
                std::fs::canonicalize(&existing_abs).unwrap_or(existing_abs);
            let canon_target =
                std::fs::canonicalize(target).unwrap_or_else(|_| target.to_path_buf());
            if canon_existing == canon_target {
                return Ok(());
            }
            bail!(
                "{} is already a symlink pointing to {} (expected {}) — refusing to clobber",
                link.display(),
                canon_existing.display(),
                canon_target.display()
            );
        }
        Ok(_) => bail!(
            "{} already exists and is not a symlink — refusing to clobber",
            link.display()
        ),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            symlink(target, link).with_context(|| {
                format!("symlinking {} -> {}", link.display(), target.display())
            })?;
            Ok(())
        }
        Err(e) => Err(e).context(format!("inspecting {}", link.display())),
    }
}

fn ensure_gitignore(project_dir: &Path) -> Result<()> {
    let p = project_dir.join(".gitignore");
    let body = if p.exists() {
        std::fs::read_to_string(&p)?
    } else {
        String::new()
    };
    let already = body.lines().any(|l| {
        let t = l.trim();
        t == "specs/" || t == "/specs/" || t == "specs" || t == "/specs"
    });
    if already {
        return Ok(());
    }
    let mut new_body = body;
    if !new_body.is_empty() && !new_body.ends_with('\n') {
        new_body.push('\n');
    }
    new_body.push_str("specs/\n");
    std::fs::write(&p, new_body)?;
    Ok(())
}
