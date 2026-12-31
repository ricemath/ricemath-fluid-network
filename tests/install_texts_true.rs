//! Given the pages for users, verify that no page says that a package is absent from a registry,
//! and that the install command of the C# and Java pages comes before the build steps.
//! The pages are read at run time; a folder that is absent is skipped with a message.

use std::fs;
use std::path::{Path, PathBuf};

/// Registries whose package pages stay for ever; a page must not say that a package is absent from them.
const REGISTRIES: [&str; 6] = ["nuget", "maven central", "npm", "cpan", "pypi", "crates.io"];
/// Phrases that say that a package is absent. A match counts when a registry name follows within 40 characters.
const ABSENT_PHRASES: [&str; 3] = ["not on ", "not yet on ", "not in "];
/// The sentence that comes before the build steps of an install text.
const BUILD_SENTENCE: &str =
    "If the registry does not have this version, build it from the source:";
/// Language folders whose top page is a user page.
const LANGUAGE_FOLDERS: [&str; 17] = [
    "csharp",
    "vb",
    "java",
    "kotlin",
    "perl",
    "wasm",
    "python",
    "excel",
    "excel-xll",
    "r",
    "go",
    "php",
    "swift",
    "ada",
    "fortran",
    "cobol",
    "matlab",
];

/// Gives the sentences of `text` that say that a package is absent from a registry.
fn absent_sentences(text: &str) -> Vec<String> {
    let lower = text.to_lowercase();
    let mut found = Vec::new();
    for phrase in ABSENT_PHRASES {
        let mut from = 0;
        while let Some(at) = lower[from..].find(phrase) {
            let start = from + at;
            let window: String = lower[start..].chars().take(phrase.len() + 40).collect();
            if REGISTRIES.iter().any(|name| window.contains(name)) {
                found.push(window);
            }
            from = start + phrase.len();
        }
    }
    found
}

/// Gives one finding line per absent-package sentence, naming the page.
fn findings(page: &str, text: &str) -> Vec<String> {
    absent_sentences(text)
        .into_iter()
        .map(|sentence| format!("{page}: {sentence}"))
        .collect()
}

/// Gives the path of a file of the repository.
fn repo_path(rel: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(rel)
}

/// Adds the Markdown files under `dir` to `out`; an absent folder gives a message.
fn collect_md(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        eprintln!("folder {} is absent; skipped", dir.display());
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_md(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "md") {
            out.push(path);
        }
    }
}

/// Gives the user pages: the crate page, the Markdown of docs/ and the top page of each language folder.
fn user_pages() -> Vec<PathBuf> {
    let mut out = vec![repo_path("README.md")];
    collect_md(&repo_path("docs"), &mut out);
    for folder in LANGUAGE_FOLDERS {
        if repo_path(folder).is_dir() {
            out.push(repo_path(folder).join("README.md"));
        } else {
            eprintln!("folder {folder} is absent; skipped");
        }
    }
    out.retain(|page| page.is_file());
    out
}

/// Checks that the install command `command` of page `rel` comes before the build sentence and the build steps.
fn install_before_build(rel: &str, command: &str) {
    let Ok(text) = fs::read_to_string(repo_path(rel)) else {
        eprintln!("{rel} is absent; skipped");
        return;
    };
    let install = text
        .find(command)
        .unwrap_or_else(|| panic!("{rel}: no {command}"));
    let sentence = text
        .find(BUILD_SENTENCE)
        .unwrap_or_else(|| panic!("{rel}: no build sentence"));
    let build = text
        .find("cargo build")
        .unwrap_or_else(|| panic!("{rel}: no build step"));
    assert!(
        install < sentence && sentence < build,
        "{rel}: the install command must come before the build steps"
    );
}

#[test]
fn given_user_pages_when_scanning_then_no_page_says_a_package_is_absent_from_a_registry() {
    let mut bad = Vec::new();
    for page in user_pages() {
        let rel = page
            .strip_prefix(repo_path(""))
            .unwrap_or(&page)
            .display()
            .to_string();
        let text = fs::read_to_string(&page).unwrap_or_default();
        bad.extend(findings(&rel, &text));
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn given_page_with_not_on_nuget_sentence_when_checking_then_it_fails_and_names_the_page() {
    let text = "The package is not on NuGet yet.";
    let found = findings("csharp/README.md", text);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].starts_with("csharp/README.md: "), "{found:?}");
}

#[test]
fn given_page_with_the_build_sentence_when_checking_then_it_passes() {
    let text = "If the registry does not have this version, build it from the source:";
    assert_eq!(findings("java/README.md", text), Vec::<String>::new());
}

#[test]
fn given_csharp_page_when_reading_install_then_the_command_comes_before_the_build_steps() {
    install_before_build(
        "csharp/README.md",
        "dotnet add package RiceMath.FluidNetwork",
    );
}

#[test]
fn given_java_page_when_reading_install_then_the_dependency_comes_before_the_build_steps() {
    install_before_build(
        "java/README.md",
        "<artifactId>ricemath-fluid-network</artifactId>",
    );
}
