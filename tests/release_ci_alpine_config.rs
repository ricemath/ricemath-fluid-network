//! Gate test for the Alpine job of .github/workflows/release-ci.yml.
//! The job runs its script with `sh -eu -c '...'`, so a single quote inside the
//! script would end the argument early. This test reads the script text of the
//! job, checks that it holds no single quote, and runs each `--config` argument
//! through `sh` the way the job does, to check that cargo gets the quoted path.

use std::fs;
use std::process::Command;

const CONFIG_PATH: &str = "vendor/generated/num-core";
const JOB_START: &str = "\"$LIB_MUSL_IMAGE\" sh -eu -c '";

fn workflow_text() -> String {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/.github/workflows/release-ci.yml"
    );
    fs::read_to_string(path).expect("release-ci.yml is readable")
}

// The script of the Alpine job: the lines between `sh -eu -c '` and the line that holds only `'`.
fn alpine_script(workflow: &str) -> String {
    let mut script = Vec::new();
    let mut found = false;
    for line in workflow.lines() {
        if !found {
            found = line.contains(JOB_START);
            continue;
        }
        if line.trim() == "'" {
            break;
        }
        script.push(line);
    }
    assert!(
        found,
        "the Alpine job script was not found in release-ci.yml"
    );
    script.join("\n")
}

#[test]
fn alpine_script_has_no_single_quote() {
    let script = alpine_script(&workflow_text());
    assert!(
        !script.contains('\''),
        "the Alpine job script must not hold a single quote, found in:\n{script}"
    );
}

#[test]
fn alpine_config_arguments_reach_cargo_with_quoted_path() {
    let script = alpine_script(&workflow_text());
    let expected = format!("patch.crates-io.ricemath-core.path=\"{CONFIG_PATH}\"");
    let mut count = 0;
    for line in script.lines() {
        let Some(pos) = line.find("--config ") else {
            continue;
        };
        // The argument is the rest of the line; a trailing `)` closes the enclosing subshell.
        let word = line[pos + "--config ".len()..].trim_end_matches(')');
        let out = Command::new("sh")
            .arg("-c")
            .arg(format!("printf '%s' {word}"))
            .output()
            .expect("sh runs");
        assert!(out.status.success(), "sh failed on argument {word}");
        let got = String::from_utf8(out.stdout).expect("utf-8 output");
        assert_eq!(got, expected, "argument {word} reached cargo as {got}");
        count += 1;
    }
    assert_eq!(count, 2, "the Alpine job must pass --config twice");
}
