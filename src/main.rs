use std::{
    os::unix::process::CommandExt,
    path::{Path, PathBuf},
    sync::Mutex,
};

use clap::Parser;
use color_eyre::eyre::{self, Context, OptionExt};
use dark_light::Mode;
use ignore::{WalkBuilder, WalkState};
use skim::prelude::*;

use crate::disk_cache::Cache;

mod disk_cache;

/// List all projects
#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// Root paths to search (default: ~/dev ~/work)
    root: Option<Vec<PathBuf>>,

    /// Clear the cache before running
    #[clap(short, long)]
    clear: bool,

    /// Non-interactive mode: print all found directories to stdout
    #[clap(short, long)]
    list: bool,

    /// Assume the project is given on the command line and activate it directly
    #[clap(short, long)]
    path: Option<String>,
}

/// Open the session for a project, replacing this process.
fn activate(path: &Path) -> eyre::Result<()> {
    let error = std::process::Command::new("tnew").arg(path).exec();
    Err(error).wrap_err("running `tnew`")
}

fn expand_user(given: impl AsRef<str>) -> eyre::Result<PathBuf> {
    let given = given.as_ref();
    if !given.contains('~') {
        return Ok(PathBuf::from(given));
    }

    let home_dir = std::env::home_dir().ok_or_eyre("No home dir found")?;
    let s = given.replace('~', &home_dir.display().to_string());
    Ok(PathBuf::from(s))
}

fn project_root_from_marker(path: &Path) -> Option<&Path> {
    let is_project_marker = path.file_name().is_some_and(|name| {
        (name == ".git" && (path.is_dir() || path.is_file())) || (name == ".jj" && path.is_dir())
    });
    if !is_project_marker {
        return None;
    }

    path.parent()
}

fn worktree_repo_root(path: &Path) -> Option<PathBuf> {
    let git_file = path.join(".git");
    if !git_file.is_file() {
        return None;
    }

    let git_file_contents = std::fs::read_to_string(git_file).ok()?;
    let git_dir = PathBuf::from(git_file_contents.strip_prefix("gitdir:")?.trim());
    let git_dir = if git_dir.is_absolute() {
        git_dir
    } else {
        path.join(git_dir)
    };

    let common_dir = PathBuf::from(
        std::fs::read_to_string(git_dir.join("commondir"))
            .ok()?
            .trim(),
    );
    let common_dir = if common_dir.is_absolute() {
        common_dir
    } else {
        git_dir.join(common_dir)
    }
    .canonicalize()
    .ok()?;

    if common_dir.file_name().is_some_and(|name| name == ".git") {
        common_dir.parent().map(Path::to_path_buf)
    } else {
        Some(common_dir)
    }
}

fn main() -> eyre::Result<()> {
    color_eyre::install().wrap_err("Installing color-eyre handler")?;
    let args = Args::parse();

    let cache = Arc::new(Mutex::new(Cache::new()));
    if args.clear
        && let Err(_e) = cache.lock().unwrap().clear()
    {
        todo!()
    };

    if let Some(path) = args.path {
        let full_path = expand_user(path)
            .context("failed to expand ~ for user directory")?
            .canonicalize()
            .wrap_err("Given path does not exist")?;
        {
            let mut c = cache.lock().unwrap();
            c.record_visit(&full_path);
            c.save().unwrap();
        }
        return activate(&full_path);
    }

    let home = dirs::home_dir().ok_or_else(|| eyre::eyre!("Calculating home directory"))?;
    let roots = args
        .root
        .unwrap_or_else(|| vec![home.join("dev"), home.join("work")]);

    let walker = if roots.len() == 1 {
        WalkBuilder::new(&roots[0])
    } else {
        let mut builder = WalkBuilder::new(&roots[0]);
        for root in roots.iter().skip(1) {
            builder.add(root);
        }
        builder
    }
    .follow_links(false)
    .ignore(true)
    .git_ignore(true)
    .git_global(true)
    .git_exclude(true)
    .standard_filters(false)
    .build_parallel();

    let (tx, rx) = unbounded();

    cache.lock().unwrap().prepopulate_with(tx.clone());

    let background_cache = cache.clone();
    std::thread::spawn(move || {
        walker.run(|| {
            Box::new({
                let cache = background_cache.clone();
                let tx = tx.clone();

                move |entry| {
                    if let Ok(entry) = entry {
                        let path = entry.path();

                        if path.is_dir()
                            && (path.ends_with(".venv")
                                || path.ends_with("node_modules")
                                || path.ends_with("venv")
                                || path.ends_with("__pycache__")
                                || path.extension().is_some_and(|ext| ext == "jj"))
                        {
                            return WalkState::Skip;
                        }

                        let Some(path) = project_root_from_marker(path) else {
                            return WalkState::Continue;
                        };

                        let pb = path.to_path_buf();
                        if cache.lock().unwrap().add_to_cache(pb.clone()) {
                            let item: Arc<dyn SkimItem> = Arc::new(SelectablePath::new(pb));
                            let _ = tx.send(item);
                        }
                    }
                    WalkState::Continue
                }
            })
        });
    });

    if args.list {
        for item in rx {
            let path = (*item).as_any().downcast_ref::<SelectablePath>().unwrap();
            println!("{}", path.display_text());
        }

        cache.lock().unwrap().save().unwrap();
        return Ok(());
    }

    let system_colour_theme = dark_light::detect().unwrap_or(Mode::Dark);
    let options = SkimOptions {
        color: match system_colour_theme {
            dark_light::Mode::Dark => Some("dark".to_string()),
            _ => Some("light".to_string()),
        },
        ..Default::default()
    };

    let selected = Skim::run_with(&options, Some(rx)).ok_or_eyre("running fuzzy finder")?;

    cache.lock().unwrap().save().unwrap();

    if selected.is_abort {
        return Ok(());
    }

    let items = selected
        .selected_items
        .into_iter()
        .map(|item| {
            let item = (*item).as_any().downcast_ref::<SelectablePath>().unwrap();
            item.path.clone()
        })
        .collect::<Vec<_>>();
    let chosen_path = items.first().unwrap();

    {
        let mut c = cache.lock().unwrap();
        c.record_visit(chosen_path);
        c.save().unwrap();
    }

    activate(chosen_path)
}

#[derive(Debug)]
struct SelectablePath {
    path: PathBuf,
    repo_root: Option<PathBuf>,
}

impl SelectablePath {
    fn new(path: PathBuf) -> Self {
        let repo_root = worktree_repo_root(&path);
        Self { path, repo_root }
    }

    fn display_text(&self) -> String {
        match &self.repo_root {
            Some(repo_root) => {
                format!("{} (repo: {})", self.path.display(), repo_root.display())
            }
            None => self.path.display().to_string(),
        }
    }
}

impl SkimItem for SelectablePath {
    fn text(&self) -> Cow<'_, str> {
        Cow::Owned(self.display_text())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn git_worktree_marker_file_identifies_project_root() {
        let temp_root = std::env::temp_dir().join(format!(
            "listprojects-worktree-marker-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&temp_root).unwrap();
        let marker = temp_root.join(".git");
        std::fs::write(&marker, "gitdir: /tmp/main/.git/worktrees/example\n").unwrap();

        assert_eq!(project_root_from_marker(&marker), Some(temp_root.as_path()));

        std::fs::remove_file(marker).unwrap();
        std::fs::remove_dir(temp_root).unwrap();
    }

    #[test]
    fn git_worktree_display_names_root_repository() {
        let temp_root = std::env::temp_dir().join(format!(
            "listprojects-worktree-display-{}",
            std::process::id()
        ));
        let repo_root = temp_root.join("repo");
        let git_dir = repo_root.join(".git/worktrees/example");
        let worktree_root = temp_root.join("worktree");
        std::fs::create_dir_all(&git_dir).unwrap();
        std::fs::create_dir_all(&worktree_root).unwrap();
        let expected_repo_root = repo_root.canonicalize().unwrap();
        std::fs::write(git_dir.join("commondir"), "../..\n").unwrap();
        std::fs::write(
            worktree_root.join(".git"),
            format!("gitdir: {}\n", git_dir.display()),
        )
        .unwrap();

        let item = SelectablePath::new(worktree_root.clone());

        assert_eq!(item.repo_root, Some(expected_repo_root.clone()));
        assert_eq!(
            item.display_text(),
            format!(
                "{} (repo: {})",
                worktree_root.display(),
                expected_repo_root.display()
            )
        );

        std::fs::remove_dir_all(temp_root).unwrap();
    }
}
