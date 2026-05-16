use anyhow::Result;

use crate::config;

pub fn run(project: Option<String>) -> Result<()> {
    let cfg = config::Config::load()?;
    let (name, _) = cfg.resolve_project(project)?;
    let home = config::home()?;
    println!("export SPECIFY_FEATURE={}", posix_quote(&name));
    println!(
        "export SPECKIT_HOME={}",
        posix_quote(&home.to_string_lossy())
    );
    Ok(())
}

/// Quote a value so it can be embedded verbatim in a POSIX shell command.
/// Strings made entirely of "safe" characters are returned unquoted; everything else
/// is wrapped in single quotes with embedded single quotes escaped as `'\''`.
fn posix_quote(s: &str) -> String {
    let safe = |c: char| {
        c.is_ascii_alphanumeric()
            || matches!(
                c,
                '_' | '-' | '/' | '.' | ':' | '@' | '%' | '+' | ','
            )
    };
    if !s.is_empty() && s.chars().all(safe) {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len() + 2);
    out.push('\'');
    for c in s.chars() {
        if c == '\'' {
            out.push_str("'\\''");
        } else {
            out.push(c);
        }
    }
    out.push('\'');
    out
}
