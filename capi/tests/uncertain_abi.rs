//! Checks the optional uncertainty header, its note text export and its packaging.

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

#[test]
fn plain_header_has_no_uncertainty_declarations() {
    let h = read("capi/include/ricemath_fluidnetwork.h");
    assert_ne!(h, "");
    assert!(!h.contains("rm_measured") && !h.contains("note_text"));
}

#[test]
#[cfg(all(unix, not(target_env = "musl")))]
fn both_headers_compile_in_either_order_in_c_and_cpp() {
    if !tool_present("cc", "--version") {
        return;
    }
    if !tool_present("c++", "--version") {
        return;
    }
    let dir = format!("{}/../target/capi-abi-test", env!("CARGO_MANIFEST_DIR"));
    std::fs::create_dir_all(&dir).unwrap();
    let other = "#ifndef RM_MEASURED_DEFINED\n#define RM_MEASURED_DEFINED\ntypedef struct { double value, std_dev; } rm_measured;\n#endif\n";
    let u = "#include \"ricemath_fluid_network_uncertain.h\"\n";
    let p = "#include \"ricemath_fluidnetwork.h\"\n";
    for (i, first) in [true, false].iter().enumerate() {
        let src = if *first {
            format!("{u}{p}{other}")
        } else {
            format!("{other}{p}{u}")
        };
        let file = format!("{dir}/order{i}.c");
        std::fs::write(&file, src).unwrap();
        for (cc, std, cpp) in [("cc", "-std=c99", false), ("c++", "-std=c++11", true)] {
            let mut c = Command::new(cc);
            c.args([
                std,
                "-Wall",
                "-Wextra",
                "-Werror",
                "-pedantic",
                "-fsyntax-only",
            ]);
            c.arg(format!("-I{}/capi/include", root()));
            if cpp {
                c.args(["-x", "c++"]);
            }
            let out = c.arg(&file).output().unwrap();
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
    }
}

#[test]
fn release_workflow_packages_both_headers() {
    let w = read(".github/workflows/c-release.yml");
    assert!(w.contains("ricemath_fluid_network_uncertain.h"));
    assert!(w.contains("include/$LIB_HEADER_UNCERTAIN"));
}

#[test]
fn gate_symbol_check_reads_both_headers() {
    let g = read("tools/gate.sh");
    assert!(g.contains("ricemath_fluid_network_uncertain.h"));
}

#[test]
fn note_text_is_static_text() {
    let t = |n| {
        let p = ricemath_fluid_network_capi::rm_fluid_network_note_text(n);
        // SAFETY: the function returns a static null-terminated text.
        unsafe { std::ffi::CStr::from_ptr(p) }
            .to_str()
            .unwrap()
            .to_owned()
    };
    assert_eq!(t(0), "none");
    assert_eq!(t(1 + 256), "near_limit");
    assert_eq!(t(2 + 256 * 5), "unavailable");
    assert_eq!(t(-1), "unknown");
}
