use anyhow::Result;

use crate::config;

pub fn run() -> Result<()> {
    let cfg = config::Config::load()?;
    if cfg.projects.is_empty() {
        println!("No projects linked.");
        return Ok(());
    }
    let width = cfg.projects.keys().map(|k| k.len()).max().unwrap_or(0);
    for (name, dir) in &cfg.projects {
        println!("{:<width$}  {}", name, dir.display(), width = width);
    }
    Ok(())
}
