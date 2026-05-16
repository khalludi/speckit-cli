use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub repo_url: Option<String>,
    #[serde(default)]
    pub projects: BTreeMap<String, PathBuf>,
}

pub fn home() -> Result<PathBuf> {
    if let Ok(s) = std::env::var("SPECKIT_HOME") {
        if !s.is_empty() {
            return Ok(PathBuf::from(s));
        }
    }
    let h = dirs::home_dir().ok_or_else(|| anyhow!("could not determine home directory"))?;
    Ok(h.join(".speckit"))
}

pub fn bare_repo_path() -> Result<PathBuf> {
    Ok(home()?.join(".repo"))
}

pub fn worktree_path(name: &str) -> Result<PathBuf> {
    Ok(home()?.join(name))
}

pub fn config_path() -> Result<PathBuf> {
    Ok(home()?.join("config.toml"))
}

impl Config {
    pub fn load() -> Result<Self> {
        let p = config_path()?;
        if !p.exists() {
            return Ok(Self::default());
        }
        let s = std::fs::read_to_string(&p)
            .with_context(|| format!("reading {}", p.display()))?;
        let cfg: Config =
            toml::from_str(&s).with_context(|| format!("parsing {}", p.display()))?;
        Ok(cfg)
    }

    pub fn save(&self) -> Result<()> {
        let p = config_path()?;
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("creating {}", parent.display()))?;
        }
        let s = toml::to_string_pretty(self)?;
        std::fs::write(&p, s).with_context(|| format!("writing {}", p.display()))?;
        Ok(())
    }

    /// Find the project whose directory contains `path`, returning the deepest match.
    pub fn find_project_for_path(&self, path: &Path) -> Option<(&str, &Path)> {
        let canon = std::fs::canonicalize(path).ok()?;
        let mut best: Option<(&str, &Path, usize)> = None;
        for (name, dir) in &self.projects {
            let dir_canon = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.clone());
            if canon.starts_with(&dir_canon) {
                let depth = dir_canon.components().count();
                if best.map_or(true, |(_, _, d)| depth > d) {
                    best = Some((name.as_str(), dir.as_path(), depth));
                }
            }
        }
        best.map(|(n, d, _)| (n, d))
    }

    /// Resolve the project to act on: explicit `--project` wins, else auto-detect from cwd.
    pub fn resolve_project(&self, explicit: Option<String>) -> Result<(String, PathBuf)> {
        if let Some(name) = explicit {
            let dir = self
                .projects
                .get(&name)
                .ok_or_else(|| anyhow!("project '{}' is not linked", name))?
                .clone();
            return Ok((name, dir));
        }
        let cwd = std::env::current_dir()?;
        let (name, dir) = self.find_project_for_path(&cwd).ok_or_else(|| {
            anyhow!("could not auto-detect project from current directory; use --project")
        })?;
        Ok((name.to_string(), dir.to_path_buf()))
    }
}
