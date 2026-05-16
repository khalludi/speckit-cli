use anyhow::{bail, Context, Result};
use std::path::Path;
use std::process::{Command, Stdio};

fn run_inherit(cmd: &mut Command) -> Result<()> {
    let status = cmd
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .with_context(|| format!("running {:?}", cmd))?;
    if !status.success() {
        bail!("git command failed: {:?}", cmd);
    }
    Ok(())
}

fn run_capture(cmd: &mut Command) -> Result<String> {
    let out = cmd
        .stderr(Stdio::piped())
        .output()
        .with_context(|| format!("running {:?}", cmd))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        bail!("git command failed: {:?}: {}", cmd, err.trim());
    }
    Ok(String::from_utf8(out.stdout)?.trim_end().to_string())
}

fn run_silent_status(cmd: &mut Command) -> Result<bool> {
    let status = cmd
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .with_context(|| format!("running {:?}", cmd))?;
    Ok(status.success())
}

pub fn clone_bare(url: &str, dest: &Path) -> Result<()> {
    run_inherit(Command::new("git").args(["clone", "--bare", url]).arg(dest))
}

pub fn init_bare(dest: &Path) -> Result<()> {
    run_inherit(Command::new("git").args(["init", "--bare"]).arg(dest))
}

pub fn branch_exists(bare: &Path, branch: &str) -> Result<bool> {
    run_silent_status(
        Command::new("git")
            .arg("-C")
            .arg(bare)
            .args(["show-ref", "--verify", "--quiet"])
            .arg(format!("refs/heads/{}", branch)),
    )
}

pub fn has_any_commits(bare: &Path) -> Result<bool> {
    run_silent_status(
        Command::new("git")
            .arg("-C")
            .arg(bare)
            .args(["rev-parse", "--verify", "--quiet", "HEAD"]),
    )
}

pub fn worktree_add_existing(bare: &Path, path: &Path, branch: &str) -> Result<()> {
    run_inherit(
        Command::new("git")
            .arg("-C")
            .arg(bare)
            .args(["worktree", "add"])
            .arg(path)
            .arg(branch),
    )
}

pub fn worktree_add_new_branch(bare: &Path, path: &Path, branch: &str) -> Result<()> {
    run_inherit(
        Command::new("git")
            .arg("-C")
            .arg(bare)
            .args(["worktree", "add", "-b", branch])
            .arg(path),
    )
}

/// Seed a fresh branch in an empty bare repo by writing an empty commit via plumbing.
/// Avoids `git worktree add --orphan`, which only exists in git ≥ 2.42.
pub fn seed_empty_branch(bare: &Path, branch: &str) -> Result<()> {
    let tree = {
        let out = Command::new("git")
            .arg("-C")
            .arg(bare)
            .arg("mktree")
            .stdin(Stdio::null())
            .stderr(Stdio::piped())
            .output()
            .context("running git mktree")?;
        if !out.status.success() {
            bail!(
                "git mktree failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            );
        }
        String::from_utf8(out.stdout)?.trim_end().to_string()
    };

    let message = format!("Initialize {} branch", branch);
    let commit = {
        let out = Command::new("git")
            .arg("-C")
            .arg(bare)
            .args(["commit-tree", &tree, "-m", &message])
            .env("GIT_AUTHOR_NAME", "speckit-cli")
            .env("GIT_AUTHOR_EMAIL", "speckit-cli@localhost")
            .env("GIT_COMMITTER_NAME", "speckit-cli")
            .env("GIT_COMMITTER_EMAIL", "speckit-cli@localhost")
            .stderr(Stdio::piped())
            .output()
            .context("running git commit-tree")?;
        if !out.status.success() {
            bail!(
                "git commit-tree failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            );
        }
        String::from_utf8(out.stdout)?.trim_end().to_string()
    };

    run_inherit(
        Command::new("git")
            .arg("-C")
            .arg(bare)
            .arg("update-ref")
            .arg(format!("refs/heads/{}", branch))
            .arg(&commit),
    )
}

pub fn worktree_remove(bare: &Path, path: &Path) -> Result<()> {
    run_inherit(
        Command::new("git")
            .arg("-C")
            .arg(bare)
            .args(["worktree", "remove", "--force"])
            .arg(path),
    )
}

pub fn add_all(worktree: &Path) -> Result<()> {
    run_inherit(
        Command::new("git")
            .arg("-C")
            .arg(worktree)
            .args(["add", "-A"]),
    )
}

pub fn has_staged_changes(worktree: &Path) -> Result<bool> {
    // `diff --cached --quiet` exits 0 when nothing is staged, 1 when there are staged changes.
    let success = run_silent_status(
        Command::new("git")
            .arg("-C")
            .arg(worktree)
            .args(["diff", "--cached", "--quiet"]),
    )?;
    Ok(!success)
}

pub fn commit(worktree: &Path, message: &str) -> Result<()> {
    run_inherit(
        Command::new("git")
            .arg("-C")
            .arg(worktree)
            .args(["commit", "-m", message]),
    )
}

pub fn has_remote(worktree: &Path, name: &str) -> Result<bool> {
    run_silent_status(
        Command::new("git")
            .arg("-C")
            .arg(worktree)
            .args(["remote", "get-url", name]),
    )
}

pub fn push(worktree: &Path) -> Result<()> {
    run_inherit(
        Command::new("git")
            .arg("-C")
            .arg(worktree)
            .args(["push", "-u", "origin", "HEAD"]),
    )
}

pub fn fetch(worktree: &Path) -> Result<()> {
    run_inherit(
        Command::new("git")
            .arg("-C")
            .arg(worktree)
            .args(["fetch", "--all", "--prune"]),
    )
}

pub fn merge_ff_only(worktree: &Path) -> Result<()> {
    run_inherit(
        Command::new("git")
            .arg("-C")
            .arg(worktree)
            .args(["merge", "--ff-only"]),
    )
}

pub fn current_branch(worktree: &Path) -> Result<String> {
    run_capture(
        Command::new("git")
            .arg("-C")
            .arg(worktree)
            .args(["rev-parse", "--abbrev-ref", "HEAD"]),
    )
}

pub fn porcelain_status(worktree: &Path) -> Result<String> {
    run_capture(
        Command::new("git")
            .arg("-C")
            .arg(worktree)
            .args(["status", "--porcelain"]),
    )
}
