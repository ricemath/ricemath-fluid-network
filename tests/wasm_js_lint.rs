//! Given `wasm/js/fluid-network.js`, when `tsc` checks it with lint standard v1, then
//! TS7006, TS2349, TS2339, TS2345, TS2538 and TS7019 are absent.
//!
//! The lint config lists `*.js` and then `*.d.ts`. TypeScript drops `fluid-network.js`
//! when the sibling declaration is a higher-priority extension, so `tsc -p` on that
//! config never sees the wrapper. This test checks a copy without a sibling declaration
//! and verifies that its inferred loader type matches the published declaration.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const CODES: [&str; 6] = ["TS7006", "TS2349", "TS2339", "TS2345", "TS2538", "TS7019"];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn json_path(path: &Path) -> String {
    let text = path.to_str().expect("path is utf-8");
    // A char quote in this file breaks the lint scanner's string mask, so name the
    // characters by scalar value.
    let quote = '\u{0022}';
    let slash = '\u{005c}';
    assert!(!text.contains(quote) && !text.contains(slash), "{text}");
    text.to_owned()
}

fn tsc_ready() -> bool {
    Command::new("tsc")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success())
}

fn assert_no_listed_codes(output: &Output) {
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.status.success(), "{text}");
    for code in CODES {
        assert!(!text.contains(code), "{code} in {text}");
    }
}

#[test]
fn fluid_network_js_has_no_listed_tsc_findings() {
    let repo = root();
    let source = fs::read_to_string(repo.join("wasm/js/fluid-network.js")).expect("read wrapper");
    assert!(
        !source.contains("@ts-nocheck"),
        "checkJs must see the wrapper"
    );
    assert!(!source.contains("@ts-ignore"));
    assert!(!source.contains("@ts-expect-error"));
    let baseline = Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", "tools/lint/baseline.txt"])
        .current_dir(&repo)
        .output()
        .expect("run tools/parts.py");
    assert!(baseline.status.success(), "tools/parts.py --show failed");
    let baseline = String::from_utf8(baseline.stdout).expect("utf-8");
    assert!(
        !baseline
            .lines()
            .any(|line| line.contains("wasm/js/fluid-network.js")),
        "baseline must not count the wrapper"
    );
    if !tsc_ready() {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: tsc"
        );
        eprintln!("package check: tsc is not installed");
        return;
    }
    let config =
        std::env::temp_dir().join(format!("fluid-network-lint-{}.json", std::process::id()));
    // .mjs: the copy has no package.json with "type": "module" next to it, and the wrapper
    // uses import.meta, which only an ES module allows.
    let implementation = config.with_extension("mjs");
    let declaration = json_path(&repo.join("wasm/js/fluid-network.js"));
    // The probe lives outside the package, so resolve its runtime dependency from
    // the checkout as well as its declaration imports.
    let number_forms = json_path(&repo.join("wasm/js/number-forms.js"));
    let checked_source = format!(
        "{}\n/** @type {{typeof import('{declaration}').load}} */\nconst checkedLoad = load;\nvoid checkedLoad;\n",
        source
            .replace("'./fluid-network.js'", &format!("'{declaration}'"))
            .replace("'./number-forms.js'", &format!("'{number_forms}'")),
    );
    fs::write(&implementation, checked_source).expect("write implementation type probe");
    let body = format!(
        "{{\n  \"extends\": \"{}\",\n  \"files\": [\"{}\", \"{}\"]\n}}\n",
        json_path(&repo.join("tools/lint/tsconfig.lint.json")),
        json_path(&implementation),
        json_path(&repo.join("wasm/js/fluid-network.d.ts")),
    );
    fs::write(&config, body).expect("write temp tsconfig");
    let output = Command::new("tsc")
        .args(["-p"])
        .arg(&config)
        .args(["--pretty", "false", "--noEmit"])
        .output()
        .expect("run tsc");
    let removed = fs::remove_file(&config);
    assert!(removed.is_ok(), "remove temp tsconfig");
    fs::remove_file(&implementation).expect("remove implementation type probe");
    assert_no_listed_codes(&output);
}
