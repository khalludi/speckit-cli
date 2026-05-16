use anyhow::{bail, Result};

/// Project names must match `[a-z][a-z0-9_-]*` since they double as git branch names
/// and on-disk directory names.
pub fn project_name(name: &str) -> Result<()> {
    if name.is_empty() {
        bail!("project name cannot be empty");
    }
    let mut chars = name.chars();
    let first = chars.next().unwrap();
    if !first.is_ascii_lowercase() {
        bail!(
            "project name must start with a lowercase letter [a-z]: {:?}",
            name
        );
    }
    for c in chars {
        let ok = c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-';
        if !ok {
            bail!(
                "project name must match [a-z][a-z0-9_-]*: invalid char {:?} in {:?}",
                c,
                name
            );
        }
    }
    Ok(())
}
