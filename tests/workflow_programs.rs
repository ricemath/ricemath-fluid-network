//! Gate test for the release workflows: each program that a job calls must be installed
//! earlier in the same job, and each `LIB_` name that is used must be defined.
//! The workflows are not part of the packaged crate: when the folder is absent the test
//! prints a message and passes; when the folder is there, a bad file fails.

use std::fs;
use std::path::PathBuf;

fn is_comment(line: &str) -> bool {
    line.trim_start().starts_with('#')
}

// Split the text after `jobs:` into (job name, lines) at each two-space key.
fn jobs(text: &str) -> Vec<(String, Vec<&str>)> {
    let mut result: Vec<(String, Vec<&str>)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let key = line.strip_prefix("  ").filter(|r| !r.starts_with(' '));
        if let Some(name) = key.and_then(|r| r.strip_suffix(':')) {
            result.push((name.to_string(), Vec::new()));
        } else if let Some(last) = result.last_mut() {
            last.1.push(line);
        }
    }
    result
}

fn first_line(lines: &[&str], test: impl Fn(&str) -> bool) -> Option<usize> {
    lines.iter().position(|l| !is_comment(l) && test(l))
}

fn calls(line: &str, program: &str) -> bool {
    let t = line.trim_start();
    if t.starts_with("- name:") || t.starts_with("name:") {
        return false;
    }
    let t = t.trim_start_matches("- run: ");
    t.starts_with(&format!("{program} "))
        || t.contains(&format!("&& {program} "))
        || t.contains(&format!("| {program} "))
        || t.contains(&format!("-m {program} "))
}

// Every fault of one workflow text, each naming the workflow and the job or name.
fn faults(file: &str, text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut names: Vec<String> = Vec::new();
    for word in text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        if word.starts_with("LIB_") && !names.iter().any(|n| n == word) {
            names.push(word.to_string());
        }
    }
    for name in &names {
        let defined = text
            .lines()
            .any(|l| !is_comment(l) && l.trim_start().starts_with(&format!("{name}:")));
        if !defined {
            found.push(format!("{file}: {name} is used and never defined"));
        }
    }
    for (job, lines) in jobs(text) {
        if let Some(call) = first_line(&lines, |l| calls(l, "cpanm")) {
            let head = &lines[..call];
            let installed = head.iter().any(|l| l.contains("install -y cpanminus"));
            let path = head
                .iter()
                .any(|l| l.contains("PERL5LIB=") && l.contains("GITHUB_ENV"));
            if !installed || !path {
                found.push(format!(
                    "{file}: job {job} calls cpanm without an earlier install step with PERL5LIB"
                ));
            }
        }
        if let Some(call) = first_line(&lines, |l| calls(l, "pytest")) {
            let installed = lines[..call]
                .iter()
                .any(|l| l.contains("pip install") && l.contains("pytest"));
            if !installed {
                found.push(format!(
                    "{file}: job {job} calls pytest without an earlier install"
                ));
            }
        }
        let java_call = ["javac", "java", "mvn"]
            .iter()
            .filter_map(|p| first_line(&lines, |l| calls(l, p)))
            .min();
        if let Some(call) = java_call {
            let setup = lines[..call]
                .iter()
                .any(|l| l.contains("actions/setup-java@"));
            if !setup {
                found.push(format!(
                    "{file}: job {job} uses Java without an earlier setup-java step"
                ));
            }
        }
    }
    found
}

#[test]
fn release_workflows_install_what_they_call() {
    let folder: PathBuf = [env!("CARGO_MANIFEST_DIR"), ".github", "workflows"]
        .iter()
        .collect();
    if !folder.is_dir() {
        println!("no .github/workflows folder here (packaged crate); nothing to check");
        return;
    }
    let mut all = Vec::new();
    let entries = fs::read_dir(&folder).expect("read the workflows folder");
    for entry in entries {
        let path = entry.expect("folder entry").path();
        if path.extension().is_some_and(|e| e == "yml") {
            let text = fs::read_to_string(&path).expect("read a workflow");
            let name = path.file_name().expect("file name").to_string_lossy();
            all.extend(faults(&name, &text));
        }
    }
    assert!(all.is_empty(), "workflow faults:\n{}", all.join("\n"));
}

#[test]
fn undefined_lib_name_is_named() {
    let text = "env:\n  LIB_A: x\njobs:\n  t:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    let found = faults("x.yml", text);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("LIB_B"));
}

#[test]
fn missing_installs_are_found() {
    let text = "jobs:\n  t:\n    steps:\n      - run: |\n          cpanm --notest X\n          python -m pytest -q\n          mvn -B package\n";
    let found = faults("x.yml", text);
    assert_eq!(found.len(), 3, "{found:?}");
}

#[test]
fn installed_programs_pass() {
    let text = "jobs:\n  t:\n    steps:\n      - run: |\n          sudo apt-get install -y cpanminus\n          echo \"PERL5LIB=x\" >> \"$GITHUB_ENV\"\n          python -m pip install pytest\n      - uses: actions/setup-java@abc # v5\n      - run: |\n          cpanm --notest X\n          python -m pytest -q\n          mvn -B package\n";
    let found = faults("x.yml", text);
    assert_eq!(found.len(), 0, "{found:?}");
}
