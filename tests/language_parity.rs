//! Per-language gap files preserve coverage checks and independent edits.
mod language_parity {
    use std::fs;
    use std::io;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};

    const HEADER: &str = "# Functions of the C header that this language does not have yet. Write them; add no line.\n";

    struct Tree(PathBuf);

    impl Drop for Tree {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn tree(name: &str) -> io::Result<Option<Tree>> {
        let source =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/check_language_functions.py");
        if !source.is_file() {
            assert!(!Path::new(env!("CARGO_MANIFEST_DIR")).join(".git").exists());
            return Ok(None);
        }
        let root =
            std::env::temp_dir().join(format!("rm_language_parity_{name}_{}", std::process::id()));
        fs::create_dir_all(root.join("tools"))?;
        let tree = Tree(root);
        fs::copy(source, tree.0.join("tools/check_language_functions.py"))?;
        fs::create_dir_all(tree.0.join("capi/include"))?;
        fs::write(
            tree.0.join("capi/include/fluidnetwork.h"),
            "void rm_fluidnetwork_alpha(void);\nvoid rm_fluidnetwork_beta(void);\nvoid rm_fluidnetwork_gamma(void);\n",
        )?;
        for language in ["go", "java"] {
            fs::create_dir_all(tree.0.join(language))?;
            let extension = if language == "go" { "go" } else { "java" };
            fs::write(
                tree.0.join(format!("{language}/api.{extension}")),
                "gamma\n",
            )?;
        }
        Ok(Some(tree))
    }

    fn checker(root: &Path, args: &[&str]) -> io::Result<Output> {
        Command::new("python3")
            .args(["-I", "tools/check_language_functions.py"])
            .args(args)
            .current_dir(root)
            .output()
    }

    fn succeeds(output: &Output) {
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    fn rejects(output: &Output, message: &str) {
        assert!(!output.status.success());
        assert!(
            String::from_utf8_lossy(&output.stderr).contains(message),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    fn isolated_writes_only_shorten_the_language_that_changed() -> io::Result<()> {
        // Given two languages missing the same functions, when initialized, then each gets its own file.
        let Some(tree) = tree("isolated")? else {
            return Ok(());
        };
        succeeds(&checker(&tree.0, &["--write"])?);
        let folder = tree.0.join("tools/language_gaps");
        let expected = format!("{HEADER}alpha\nbeta\n");
        assert_eq!(fs::read_to_string(folder.join("go.txt"))?, expected);
        assert_eq!(fs::read_to_string(folder.join("java.txt"))?, expected);
        let untouched = fs::metadata(folder.join("java.txt"))?.modified()?;
        // Given an implemented function, when checked and rewritten, then only its language changes.
        fs::write(tree.0.join("go/api.go"), "alpha gamma\n")?;
        rejects(&checker(&tree.0, &[])?, "go: alpha is there: run --write");
        succeeds(&checker(&tree.0, &["--write"])?);
        assert_eq!(
            fs::read_to_string(folder.join("go.txt"))?,
            format!("{HEADER}beta\n")
        );
        assert_eq!(fs::read_to_string(folder.join("java.txt"))?, expected);
        assert_eq!(
            fs::metadata(folder.join("java.txt"))?.modified()?,
            untouched
        );
        // Given a newly missing function, when rewritten, then no gap is added.
        fs::write(tree.0.join("go/api.go"), "alpha\n")?;
        rejects(&checker(&tree.0, &["--write"])?, "go: gamma is absent");
        assert_eq!(
            fs::read_to_string(folder.join("go.txt"))?,
            format!("{HEADER}beta\n")
        );
        fs::write(tree.0.join("go/api.go"), "alpha beta gamma\n")?;
        succeeds(&checker(&tree.0, &["--write"])?);
        assert!(!folder.join("go.txt").exists());
        fs::write(tree.0.join("go/api.go"), "gamma\n")?;
        rejects(&checker(&tree.0, &["--write"])?, "go: alpha is absent");
        assert!(!folder.join("go.txt").exists());
        assert_eq!(fs::read_to_string(folder.join("java.txt"))?, expected);
        Ok(())
    }

    #[test]
    fn unknown_filenames_and_legacy_lists_are_errors() -> io::Result<()> {
        let Some(tree) = tree("invalid")? else {
            return Ok(());
        };
        succeeds(&checker(&tree.0, &["--write"])?);
        let folder = tree.0.join("tools/language_gaps");
        for filename in ["unknown.txt", "go.bak"] {
            // Given a wrong filename, when read or rewritten, then the checker refuses it.
            let file = folder.join(filename);
            fs::write(&file, "alpha\n")?;
            for mode in [vec![], vec!["--write"]] {
                rejects(&checker(&tree.0, &mode)?, filename);
            }
            fs::remove_file(file)?;
        }
        // Given a legacy list, when read or rewritten, then recovery commands are reported.
        fs::write(tree.0.join("tools/language_gaps.txt"), "alpha: go java\n")?;
        for mode in [vec![], vec!["--write"]] {
            let output = checker(&tree.0, &mode)?;
            rejects(&output, "git rm tools/language_gaps.txt");
            rejects(
                &output,
                "python3 -I tools/check_language_functions.py --write",
            );
        }
        Ok(())
    }

    #[test]
    fn coverage_and_exception_checks_stay_strict() -> io::Result<()> {
        let Some(tree) = tree("strict")? else {
            return Ok(());
        };
        succeeds(&checker(&tree.0, &["--write"])?);
        // Given an unlisted missing function, when checked, then the language and function are named.
        fs::write(
            tree.0.join("tools/language_gaps/go.txt"),
            format!("{HEADER}beta\n"),
        )?;
        rejects(&checker(&tree.0, &[])?, "go: alpha is absent");
        fs::create_dir_all(tree.0.join("docs"))?;
        let exceptions = tree.0.join("docs/language-coverage.md");
        // Given an unsupported excuse, when checked, then its reason is refused.
        fs::write(&exceptions, "| go | alpha | later |\n")?;
        rejects(
            &checker(&tree.0, &[])?,
            "go: alpha: this is no reason: later",
        );
        // Given a technical exception, when checked, then it covers the missing function.
        fs::write(
            &exceptions,
            "| go | alpha | incompatible representation |\n",
        )?;
        succeeds(&checker(&tree.0, &[])?);
        fs::write(tree.0.join("go/api.go"), "alpha gamma\n")?;
        rejects(
            &checker(&tree.0, &[])?,
            "go: alpha: the exception is not necessary",
        );
        Ok(())
    }

    #[test]
    fn documentation_explains_conflict_recovery() -> io::Result<()> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        if !root.join("tools/check_language_functions.py").is_file() {
            assert!(!root.join(".git").exists());
            return Ok(());
        }
        // Given contributor instructions, when read, then both pages give the same safe recovery.
        for file in ["AGENTS.md", "docs/language-coverage.md"] {
            let text = fs::read_to_string(root.join(file))?;
            let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
            for instruction in [
                "`tools/language_gaps/LANGUAGE.txt`: change only the file of your language",
                "`python3 -I tools/check_language_functions.py --write`",
                "take the version of the base",
                "when the base does not have the file, `git rm` it",
                "Never join both sides: this brings back lines of finished functions.",
            ] {
                assert!(text.contains(instruction), "{file}: missing {instruction}");
            }
        }
        Ok(())
    }

    fn git(root: &Path, args: &[&str]) -> io::Result<Output> {
        Command::new("git")
            .args(args)
            .current_dir(root)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_AUTHOR_NAME", "Test")
            .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
            .env("GIT_COMMITTER_NAME", "Test")
            .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
            .output()
    }

    #[test]
    fn different_languages_finishing_the_same_function_merge_cleanly() -> io::Result<()> {
        if Command::new("git").arg("--version").output().is_err() {
            return Ok(());
        }
        let Some(tree) = tree("merge")? else {
            return Ok(());
        };
        succeeds(&checker(&tree.0, &["--write"])?);
        // Given a common gap, when independent commits remove it for different languages, then Git merges.
        for args in [
            vec!["init", "-q"],
            vec!["add", "."],
            vec![
                "-c",
                "commit.gpgsign=false",
                "commit",
                "-qm",
                "Initial gaps",
            ],
            vec!["checkout", "-qb", "first"],
        ] {
            succeeds(&git(&tree.0, &args)?);
        }
        fs::write(tree.0.join("go/api.go"), "alpha gamma\n")?;
        succeeds(&checker(&tree.0, &["--write"])?);
        succeeds(&git(&tree.0, &["add", "."])?);
        succeeds(&git(
            &tree.0,
            &[
                "-c",
                "commit.gpgsign=false",
                "commit",
                "-qm",
                "Finish one language",
            ],
        )?);
        succeeds(&git(&tree.0, &["checkout", "-qb", "second", "HEAD~1"])?);
        fs::write(tree.0.join("java/api.java"), "alpha gamma\n")?;
        succeeds(&checker(&tree.0, &["--write"])?);
        succeeds(&git(&tree.0, &["add", "."])?);
        succeeds(&git(
            &tree.0,
            &[
                "-c",
                "commit.gpgsign=false",
                "commit",
                "-qm",
                "Finish another language",
            ],
        )?);
        succeeds(&git(
            &tree.0,
            &["-c", "commit.gpgsign=false", "merge", "--no-edit", "first"],
        )?);
        succeeds(&checker(&tree.0, &[])?);
        for language in ["go", "java"] {
            assert_eq!(
                fs::read_to_string(tree.0.join(format!("tools/language_gaps/{language}.txt")))?,
                format!("{HEADER}beta\n")
            );
        }
        Ok(())
    }
}
