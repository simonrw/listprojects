use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output},
};

/// An isolated home directory with a `tnew` that records its arguments.
struct Sandbox {
    root: PathBuf,
}

impl Sandbox {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("listprojects-{name}-{}", std::process::id()));
        fs::create_dir_all(root.join("bin")).unwrap();
        let root = root.canonicalize().unwrap();

        let tnew = root.join("bin/tnew");
        fs::write(
            &tnew,
            "#!/bin/sh\nprintf '%s\\n' \"$@\" > \"$HOME/tnew-args\"\n",
        )
        .unwrap();
        fs::set_permissions(tnew, fs::Permissions::from_mode(0o755)).unwrap();

        Self { root }
    }

    fn project(&self, name: &str) -> PathBuf {
        let path = self.root.join("dev").join(name);
        fs::create_dir_all(path.join(".git")).unwrap();
        path
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_listprojects"))
            .args(args)
            .env("HOME", &self.root)
            .env("XDG_CACHE_HOME", self.root.join("cache"))
            .env("PATH", self.root.join("bin"))
            .output()
            .unwrap()
    }

    fn list(&self) -> Vec<PathBuf> {
        let output = self.run(&["--list"]);
        assert!(output.status.success());
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .map(PathBuf::from)
            .collect()
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn path_is_handed_to_tnew() {
    let sandbox = Sandbox::new("tnew");
    let project = sandbox.project("my.repo: name");

    let output = sandbox.run(&["--path", project.to_str().unwrap()]);

    assert!(output.status.success());
    let args = fs::read_to_string(sandbox.root.join("tnew-args")).unwrap();
    assert_eq!(Path::new(args.trim_end()), project);
}

#[test]
fn missing_tnew_is_reported() {
    let sandbox = Sandbox::new("missing-tnew");
    let project = sandbox.project("project");
    fs::remove_file(sandbox.root.join("bin/tnew")).unwrap();

    let output = sandbox.run(&["--path", project.to_str().unwrap()]);

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("running `tnew`"));
}

#[test]
fn deleted_projects_are_not_listed() {
    let sandbox = Sandbox::new("deleted");
    let kept = sandbox.project("kept");
    let deleted = sandbox.project("deleted");
    fs::create_dir_all(sandbox.root.join("work")).unwrap();

    let mut before = sandbox.list();
    before.sort();
    assert_eq!(before, [deleted.clone(), kept.clone()]);

    fs::remove_dir_all(&deleted).unwrap();
    assert_eq!(sandbox.list(), [kept]);
}
