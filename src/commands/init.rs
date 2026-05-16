use anyhow::{bail, Result};

use crate::{config, git};

pub fn run(url: Option<String>) -> Result<()> {
    let bare = config::bare_repo_path()?;
    if bare.exists() {
        bail!(
            "spec repo already initialized at {} — delete it manually if you want to start over",
            bare.display()
        );
    }
    if let Some(parent) = bare.parent() {
        std::fs::create_dir_all(parent)?;
    }
    match &url {
        Some(u) => git::clone_bare(u, &bare)?,
        None => git::init_bare(&bare)?,
    }
    let mut cfg = config::Config::load()?;
    cfg.repo_url = url;
    cfg.save()?;
    println!("Initialized spec repo at {}", bare.display());
    Ok(())
}
