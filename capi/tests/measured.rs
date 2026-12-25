//! Builds and runs the C99 measured-call test and example, and checks the headers, the page and
//! the packaging of the measured calls.

#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;

#[cfg(all(unix, not(target_env = "musl")))]
use std::process::Command;
#[cfg(all(unix, not(target_env = "musl")))]
use tool_present::tool_present;

fn root() -> String {
    format!("{}/..", env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", root())).unwrap_or_default()
}

#[cfg(all(unix, not(target_env = "musl")))]
/// Builds the release library and one C source; the text is empty on success, else the reason.
fn build(source: &str, exe: &str) -> String {
    let dir = format!("{}/target/capi-measured-test", root());
    let release = Command::new(env!("CARGO"))
        .args([
            "build",
            "--offline",
            "--release",
            "-p",
            "ricemath-fluid-network-capi",
        ])
        .current_dir(root())
        .output();
    if !release.is_ok_and(|o| o.status.success()) || std::fs::create_dir_all(&dir).is_err() {
        return "library build failed".to_owned();
    }
    let cc = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic"])
        .arg(format!("-I{}/capi/include", root()))
        .arg(format!("{}/{source}", root()))
        .arg(format!(
            "{}/target/release/libricemath_fluid_network_capi.a",
            root()
        ))
        .args(["-ldl", "-lpthread", "-lm", "-o", &format!("{dir}/{exe}")])
        .output();
    match cc {
        Ok(o) if o.status.success() => String::new(),
        Ok(o) => String::from_utf8_lossy(&o.stderr).into_owned(),
        Err(e) => e.to_string(),
    }
}

#[cfg(all(unix, not(target_env = "musl")))]
fn run(exe: &str, args: &[String]) -> (bool, String) {
    let path = format!("{}/target/capi-measured-test/{exe}", root());
    match Command::new(path).args(args).output() {
        Ok(o) => (
            o.status.success(),
            String::from_utf8_lossy(&o.stdout).into_owned(),
        ),
        Err(e) => (false, e.to_string()),
    }
}

#[test]
#[cfg(all(unix, not(target_env = "musl")))]
fn c99_measured_checks_pass() {
    if !tool_present("cc", "--version") {
        return;
    }
    assert_eq!(build("capi/tests/measured.c", "measured"), "");
    let data = format!("{}/tests/data/uncertain_reference.tsv", root());
    let (ok, text) = run("measured", &[data]);
    assert!(ok, "{text}");
    assert!(text.contains("measured ok"));
}

#[test]
fn every_propagate_function_has_both_measured_forms_in_the_header() {
    let h = read("capi/include/ricemath_fluid_network_uncertain.h");
    let mut count = 0;
    for line in h
        .lines()
        .filter(|l| l.starts_with("int32_t rm_fluidnetwork_") && l.contains("_propagate("))
    {
        let name = line["int32_t rm_fluidnetwork_".len()..]
            .split("_propagate(")
            .next()
            .unwrap();
        for form in [
            format!("rm_fluid_network_{name}_u("),
            format!("rm_fluid_network_{name}_f32_u("),
        ] {
            let decl = h
                .lines()
                .find(|l| l.contains(&form))
                .unwrap_or_else(|| panic!("{form}"));
            let args = decl.split(&form).nth(1).unwrap();
            assert!(
                args.trim_end()
                    .ends_with("RmFluidnetworkErrorDetail *detail);"),
                "{decl}"
            );
            assert!(
                !args.contains("double *") && !args.contains("float *"),
                "{decl}"
            );
        }
        count += 1;
    }
    assert_eq!(count, 22);
}

#[test]
fn plain_header_is_unchanged_by_the_measured_calls() {
    let h = read("capi/include/ricemath_fluidnetwork.h");
    assert!(!h.contains("_u(") && !h.contains("rm_measured") && !h.contains("rm_fluid_network_"));
}

#[test]
#[cfg(all(unix, not(target_env = "musl")))]
fn example_output_equals_the_page_block() {
    if !tool_present("cc", "--version") {
        return;
    }
    assert_eq!(build("capi/examples/measured.c", "example"), "");
    let (ok, got) = run("example", &[]);
    assert!(ok, "{got}");
    let page = read("docs/c-api.md");
    let marker = "<!-- expected output of capi/examples/measured.c -->\n```text\n";
    let want = page
        .split(marker)
        .nth(1)
        .and_then(|r| r.split("\n```").next())
        .unwrap_or("");
    assert_eq!(got.trim_end(), want, "{got}");
}

#[test]
fn page_keeps_the_plain_section_first_and_ends_with_the_lower_level_form() {
    let page = read("docs/c-api.md");
    let at = page
        .find("## Numbers with an uncertainty")
        .expect("section");
    let rest = &page[at..];
    assert!(rest.contains("near_limit") && rest.contains("note"));
    assert!(
        rest.contains("rm_fluid_network_reynolds_u") && rest.contains("rm_fluidnetwork_reynolds(")
    );
    assert!(rest.contains("temperature"));
    let last = rest.rfind("_propagate").expect("lower-level form");
    assert!(last > rest.rfind("rm_fluid_network_reynolds_u").unwrap());
    assert!(!page[..at].contains("rm_measured"));
}

#[test]
fn gate_runs_the_measured_test() {
    assert!(read("tools/gate.sh").contains("capi/tests/measured.c"));
}
