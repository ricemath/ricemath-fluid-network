//! Given `tools/lint.sh` in a temporary git repository with two language folders and a PATH with
//! false linters, then: a clean branch names no language; a new file lints only its language; a
//! finding exits 1 and names the language; a missing tool fails.
//!
//! The crate file has no `tools/` folder: then the tests print a message and pass.
//!
//! These tests run the POSIX shell script `tools/lint.sh` and use unix file modes and symlinks,
//! so the whole file is compiled only on unix. On Windows it compiles to nothing.

#![cfg(unix)]

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const BASIC_TOOLS: [&str; 12] = [
    "git", "sh", "sort", "cut", "grep", "mktemp", "rm", "dirname", "tee", "cat", "touch", "test",
];

fn script_text() -> Option<String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tools/lint.sh");
    if !path.parent()?.is_dir() {
        println!("tools/ is not here (unpacked crate file): test skipped");
        return None;
    }
    Some(fs::read_to_string(&path).expect("tools/lint.sh is readable"))
}

fn find_tool(name: &str) -> PathBuf {
    let path = std::env::var_os("PATH").expect("PATH is set");
    std::env::split_paths(&path)
        .map(|dir| dir.join(name))
        .find(|candidate| candidate.is_file())
        .unwrap_or_else(|| panic!("tool {name} is needed by this test"))
}

fn write_exec(path: &Path, text: &str) {
    fs::write(path, text).expect("write");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("chmod");
}

struct Work {
    root: PathBuf,
    bin: PathBuf,
}

impl Work {
    fn new(name: &str, with_node: bool) -> Work {
        let script = script_text().expect("checked by caller");
        let root = std::env::temp_dir().join(format!("lint-script-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let bin = root.join("bin");
        fs::create_dir_all(&bin).expect("bin");
        for tool in BASIC_TOOLS {
            symlink(find_tool(tool), bin.join(tool)).expect("link");
        }
        if with_node {
            write_exec(&bin.join("node"), "#!/bin/sh\n! grep -q FINDING \"$2\"\n");
        }
        for fake in ["gofmt", "go", "golangci-lint", "tsc"] {
            write_exec(&bin.join(fake), "#!/bin/sh\nexit 0\n");
        }
        let repo = root.join("repo");
        fs::create_dir_all(repo.join("tools")).expect("tools");
        fs::create_dir_all(repo.join("wasm")).expect("wasm");
        fs::create_dir_all(repo.join("go")).expect("go");
        fs::write(repo.join("tools/lint.sh"), script).expect("script");
        fs::write(repo.join("wasm/a.js"), "ok\n").expect("js");
        fs::write(repo.join("go/a.go"), "package a\n").expect("go");
        let work = Work { root, bin };
        work.git(&["init", "-q"]);
        work.git(&["add", "-A"]);
        work.git(&[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.invalid",
            "commit",
            "-q",
            "-m",
            "x",
        ]);
        work.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
        work
    }

    fn repo(&self) -> PathBuf {
        self.root.join("repo")
    }

    fn git(&self, args: &[&str]) {
        let status = Command::new(self.bin.join("git"))
            .args(args)
            .current_dir(self.repo())
            .status()
            .expect("git runs");
        assert!(status.success(), "git {args:?}");
    }

    fn lint(&self, args: &[&str]) -> Output {
        Command::new(self.bin.join("sh"))
            .arg("tools/lint.sh")
            .args(args)
            .current_dir(self.repo())
            .env("PATH", &self.bin)
            .env("HOME", &self.root)
            .output()
            .expect("script runs")
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn clean_branch_names_no_language() {
    if script_text().is_none() {
        return;
    }
    let work = Work::new("clean", true);
    let output = work.lint(&[]);
    assert!(output.status.success(), "{}", stdout(&output));
    assert!(!stdout(&output).contains("lint:"), "{}", stdout(&output));
}

#[test]
fn new_file_lints_only_its_language() {
    if script_text().is_none() {
        return;
    }
    let work = Work::new("new", true);
    fs::write(work.repo().join("wasm/b.js"), "ok\n").expect("new file");
    let output = work.lint(&[]);
    let text = stdout(&output);
    assert!(output.status.success(), "{text}");
    assert!(text.contains("lint: wasm is done"), "{text}");
    assert!(!text.contains("lint: go"), "{text}");
}

#[test]
fn finding_exits_one_and_names_the_language() {
    if script_text().is_none() {
        return;
    }
    let work = Work::new("finding", true);
    fs::write(work.repo().join("wasm/b.js"), "FINDING\n").expect("new file");
    work.git(&["add", "wasm/b.js"]);
    let output = work.lint(&[]);
    let text = stdout(&output);
    assert_eq!(output.status.code(), Some(1), "{text}");
    assert!(text.contains("lint: wasm has findings"), "{text}");
    assert!(!text.contains("lint: go"), "{text}");
}

#[test]
fn missing_tool_fails() {
    if script_text().is_none() {
        return;
    }
    let work = Work::new("missing", false);
    let output = work.lint(&["--all"]);
    let text = stdout(&output);
    assert_eq!(output.status.code(), Some(1), "{text}");
    assert!(text.contains("lint: wasm has findings"), "{text}");
}
