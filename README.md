# speckit-cli

Manage [spec-kit](https://github.com/github/spec-kit) spec files in a single shared
git repo while keeping them available at the expected `specs/` path inside each
project.

## Design

`speckit-cli` keeps one **bare** clone of a shared spec repo and one **branch per
project**, then exposes each branch as a git worktree that the project links to via
a symlink:

```
$SPECKIT_HOME/                  default: ~/.speckit
├── config.toml                 spec repo URL + project map
├── .repo/                      bare clone of the shared spec repo
├── my-app/                     git worktree on branch `my-app`
└── other-svc/                  git worktree on branch `other-svc`

~/work/my-app/
├── specs -> $SPECKIT_HOME/my-app   (symlink)
└── .gitignore                       contains `specs/`
```

Why this shape:

- A single shared remote means specs live in one place and travel with their own
  history, decoupled from the project repo.
- Each project gets a dedicated branch, so specs for different projects never
  collide.
- The worktree lets you `cd ~/.speckit/my-app && git ...` like a normal repo when
  you want raw git access.
- The symlink means tools inside the project (including spec-kit itself) see
  `specs/` exactly where they expect.
- `specs/` lives in `.gitignore` so the symlink can never accidentally be tracked
  by the project's own git history.

## Quick start

```sh
# One-time: clone (or create) the shared spec repo.
speckit-cli init git@github.com:you/specs.git
# …or, with no URL, create an empty bare repo locally:
# speckit-cli init

# Inside a project directory, link it. Branch `my-app` is created on demand.
cd ~/work/my-app
speckit-cli link my-app

# Edit ~/work/my-app/specs/... like normal files, then:
speckit-cli save -m "draft spec for billing"
speckit-cli sync                         # pull others' changes (fast-forward only)
speckit-cli status                       # branch + dirty state
speckit-cli list                         # every linked project
```

## Shell environment

Some tools (including spec-kit itself) read `SPECIFY_FEATURE` and `SPECKIT_HOME`.
`speckit-cli env` prints POSIX-quoted `export` statements you can `eval` in any
POSIX shell:

```sh
eval "$(speckit-cli env)"
# expands to e.g.
#   export SPECIFY_FEATURE=my-app
#   export SPECKIT_HOME=/Users/you/.speckit
```

Drop that line in your project's direnv config, a `.envrc`, or run it manually
when you start working on a project. Without `--project`, the project name is
auto-detected from the current working directory.

## Commands

| Command | What it does |
| --- | --- |
| `init [url]` | Bare-clone the shared spec repo into `$SPECKIT_HOME/.repo/`. With no URL, creates an empty bare repo. One-time. |
| `link <name> [--dir <path>]` | Creates the worktree at `$SPECKIT_HOME/<name>/`, symlinks `<dir>/specs` to it, and adds `specs/` to `<dir>/.gitignore`. `<name>` is validated against `[a-z][a-z0-9_-]*` since it doubles as a git branch and a path. |
| `unlink <name> [--remove-worktree]` | Removes the `specs/` symlink (only if it still points at the expected worktree). With `--remove-worktree`, also removes the on-disk worktree. **Branches are never deleted.** |
| `save -m "msg" [--no-push] [--project <name>]` | `git add -A` + commit + push inside the worktree. Skips commit if nothing is staged. Skips push if no `origin` is configured. |
| `sync [--project <name>]` | `git fetch` + `git merge --ff-only`. Refuses to do anything destructive. |
| `status [--project <name>]` | Branch, worktree path, dirty state, and porcelain output. |
| `list` | All linked projects. |
| `env [--project <name>]` | Prints `export SPECIFY_FEATURE=…` and `export SPECKIT_HOME=…` for shell `eval`. Values are POSIX-quoted. |

For every command that takes `--project`, omitting the flag auto-detects the
project by matching the current working directory against the configured project
map. The deepest match wins.

## Configuration

`$SPECKIT_HOME/config.toml`:

```toml
repo_url = "git@github.com:you/specs.git"

[projects]
my-app    = "/Users/you/work/my-app"
other-svc = "/Users/you/work/other-svc"
```

`$SPECKIT_HOME` defaults to `~/.speckit` and can be overridden via the environment
variable of the same name.

## Requirements

- **git** — any reasonably modern version. When the shared bare repo is empty,
  `link` seeds an initial commit on the new branch using plumbing commands
  (`mktree`, `commit-tree`, `update-ref`) rather than `git worktree add --orphan`,
  so git ≥ 2.42 is *not* required.
- Unix-like OS — the `specs/` link is a POSIX symlink.
- Rust 1.74+ for building.

## Safety

- `link` refuses to clobber an existing `specs/` that is not already a symlink
  pointing at the expected worktree. Move or delete it yourself first.
- `unlink` does not delete branches and does not delete the worktree unless
  `--remove-worktree` is passed.
- `sync` uses `--ff-only`, so it will never auto-merge divergent histories.

## Build

```sh
cargo build --release
# binary: ./target/release/speckit-cli
```
