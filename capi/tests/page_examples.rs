//! The C examples of docs/c-api.md: each `c` block is the body of `main`. The test builds it
//! against the static library, runs it and compares the output with the `text` block after it.
//! The gate builds `target/release` before it runs the tests.

#[cfg(all(unix, not(target_env = "musl")))]
use std::fs;
#[cfg(all(unix, not(target_env = "musl")))]
use std::path::PathBuf;
#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;

#[cfg(all(unix, not(target_env = "musl")))]
use std::process::Command;
#[cfg(all(unix, not(target_env = "musl")))]
use tool_present::tool_present;

#[cfg(all(unix, not(target_env = "musl")))]
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

#[cfg(all(unix, not(target_env = "musl")))]
fn blocks(page: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut lines = page.lines();
    while let Some(line) = lines.next() {
        if line != "```c" {
            continue;
        }
        let code: Vec<&str> = lines.by_ref().take_while(|l| *l != "```").collect();
        let mut rest = lines.clone().skip_while(|l| l.is_empty());
        if rest.next() == Some("```text") {
            let text: Vec<&str> = rest.take_while(|l| *l != "```").collect();
            found.push((code.join("\n"), text.join("\n")));
        }
    }
    found
}

#[test]
#[cfg(all(unix, not(target_env = "musl")))]
fn given_each_c_example_when_run_then_output_equals_the_page_block() {
    if !tool_present("cc", "--version") {
        return;
    }
    let page = fs::read_to_string(root().join("docs/c-api.md")).expect("docs/c-api.md");
    let examples = blocks(&page);
    assert!(examples.len() >= 25, "only {} examples", examples.len());
    let library = root().join("target/release/libricemath_fluid_network_capi.a");
    assert!(library.exists(), "build the release library first");
    let dir = std::env::temp_dir().join("fnet-c-page-examples");
    fs::create_dir_all(&dir).expect("temp dir");
    for (index, (code, expected)) in examples.iter().enumerate() {
        let source = dir.join(format!("e{index}.c"));
        let program = dir.join(format!("e{index}"));
        let text = format!(
            "#include <stdio.h>\n#include \"ricemath_fluidnetwork.h\"\nint main(void)\n{{\n{code}\nreturn 0;\n}}\n"
        );
        fs::write(&source, text).expect("write source");
        let build = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
            .arg(root().join("capi/include"))
            .arg(&source)
            .arg(&library)
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&program)
            .output()
            .expect("cc");
        assert!(
            build.status.success(),
            "{code}\n{}",
            String::from_utf8_lossy(&build.stderr)
        );
        let run = Command::new(&program).output().expect("run");
        let got = String::from_utf8_lossy(&run.stdout);
        assert_eq!(got.trim_end(), expected, "{code}");
    }
}
