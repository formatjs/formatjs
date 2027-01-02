use std::process::Command;

#[test]
fn command_help_exposes_all_commands() {
    let binary = std::env::var("FORMATJS_TEST_CLI").expect("CLI test binary");
    for command in [None, Some("extract"), Some("compile"), Some("verify")] {
        let mut process = Command::new(&binary);
        if let Some(command) = command {
            process.arg(command);
        }
        let output = process.arg("--help").output().unwrap();
        assert!(output.status.success());
        let help = String::from_utf8(output.stdout).unwrap();
        assert!(help.contains(command.unwrap_or("formatjs")));
    }
}

#[test]
fn java_printf_verify_cli_reports_source_and_translation_errors() {
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("en.json");
    let target = directory.path().join("fr.json");
    std::fs::write(&source, r#"{"message":"Hello %s, %2$d"}"#).unwrap();
    std::fs::write(&target, r#"{"message":"%2$d pour %1$s %<s"}"#).unwrap();
    let run = |syntax: &str| {
        Command::new(std::env::var("FORMATJS_TEST_CLI").unwrap())
            .args([
                "verify",
                "--source-locale",
                "en",
                "--structural-equality",
                "--message-syntax",
                syntax,
            ])
            .arg(&source)
            .arg(&target)
            .output()
            .unwrap()
    };
    assert!(run("java-printf").status.success());
    std::fs::write(&target, r#"{"message":"%1$d"}"#).unwrap();
    let output = run("java-printf");
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("fr: message: Incompatible argument 1"));
    assert!(stderr.contains("Missing argument 2"));
    assert!(run("icu").status.success());
    assert!(!run("unknown").status.success());
    std::fs::write(&source, r#"{"message":"Hello %q"}"#).unwrap();
    let output = run("java-printf");
    assert!(!output.status.success());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("en: message: Invalid Java printf syntax")
    );
}

#[test]
fn android_resources_verify_cli_uses_resource_directory_locales() {
    let directory = tempfile::tempdir().unwrap();
    for (locale, message) in [("values", "%1$s %2$d"), ("values-fr", "%2$d %1$s")] {
        let folder = directory.path().join(locale);
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(
            folder.join("strings.xml"),
            format!("<resources><string name=\"s\">{message}</string></resources>"),
        )
        .unwrap();
    }
    let run = || {
        std::process::Command::new(std::env::var("FORMATJS_TEST_CLI").unwrap())
            .args([
                "verify",
                "--message-syntax",
                "android",
                "--source-locale",
                "en",
                "--structural-equality",
            ])
            .arg(directory.path().join("**/*.xml"))
            .output()
            .unwrap()
    };
    let output = run();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    std::fs::write(
        directory.path().join("values-fr/strings.xml"),
        "<resources><string name=\"s\">%1$d %2$d</string></resources>",
    )
    .unwrap();
    let output = run();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Incompatible argument 1"));
}

#[test]
fn lint_cli_report_unused_disable_directives_flag() {
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("app.tsx");
    std::fs::write(
        &file,
        "// formatjs-disable-next-line formatjs/enforce-description\nintl.formatMessage({ defaultMessage: 'Hello', description: 'greeting' });\n",
    )
    .unwrap();
    let binary = std::env::var("FORMATJS_TEST_CLI").unwrap();

    // Default (error) fails.
    let err_out = Command::new(&binary)
        .args(["lint", "--no-type-aware"])
        .arg(&file)
        .output()
        .unwrap();
    assert!(!err_out.status.success());
    assert!(String::from_utf8_lossy(&err_out.stdout).contains("formatjs/unused-disable-directive"));

    // --report-unused-disable-directives warn succeeds with warning.
    let warn_out = Command::new(&binary)
        .args([
            "lint",
            "--no-type-aware",
            "--report-unused-disable-directives",
            "warn",
        ])
        .arg(&file)
        .output()
        .unwrap();
    assert!(warn_out.status.success());
    assert!(
        String::from_utf8_lossy(&warn_out.stdout)
            .contains("warn [formatjs/unused-disable-directive]")
    );

    // --report-unused-disable-directives off succeeds silently.
    let off_out = Command::new(&binary)
        .args([
            "lint",
            "--no-type-aware",
            "--report-unused-disable-directives",
            "off",
        ])
        .arg(&file)
        .output()
        .unwrap();
    assert!(off_out.status.success());
    assert!(String::from_utf8_lossy(&off_out.stdout).trim().is_empty());
}

#[cfg(unix)]
#[test]
fn follow_links_flags_control_symlink_traversal() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    for folder in ["real", "src", "lang"] {
        std::fs::create_dir(root.join(folder)).unwrap();
    }
    std::fs::write(
        root.join("real/app.ts"),
        "intl.formatMessage({id: 'linked', defaultMessage: 'Linked'});",
    )
    .unwrap();
    std::fs::write(root.join("real/fr.json"), "{}").unwrap();
    std::fs::write(
        root.join("lang/en.json"),
        r#"{"local":{"defaultMessage":"Local"}}"#,
    )
    .unwrap();
    std::fs::write(
        root.join("real/extra.json"),
        r#"{"linked":{"defaultMessage":"Linked"}}"#,
    )
    .unwrap();
    for folder in ["src", "lang"] {
        std::os::unix::fs::symlink(root.join("real"), root.join(folder).join("linked")).unwrap();
    }

    // Absolute because the commands below run from the temp directory.
    let binary = std::fs::canonicalize(std::env::var("FORMATJS_TEST_CLI").unwrap()).unwrap();
    let run = |args: &[&str], flags: &[&str]| {
        Command::new(&binary)
            .args(args)
            .args(flags)
            .current_dir(root)
            .output()
            .unwrap()
    };
    let cases: [(&[&str], bool); 8] = [
        (&[], true),
        (&["--follow-links"], true),
        (&["--follow-links", "true"], true),
        (&["--no-follow-links", "--follow-links"], true),
        (&["--no-follow-links"], false),
        (&["--follow-links", "false"], false),
        (&["--follow-links", "--no-follow-links"], false),
        (&["--follow-links", "true", "--no-follow-links"], false),
    ];
    for (flags, follows) in cases {
        for args in [["extract", "src/**/*.ts"], ["compile", "lang/**/*.json"]] {
            let output = run(&args, flags);
            assert!(output.status.success(), "{args:?} {flags:?}: {output:?}");
            assert_eq!(
                String::from_utf8(output.stdout).unwrap().contains("linked"),
                follows,
                "{args:?} {flags:?}"
            );
        }
        // The symlinked fr.json lacks the source key, so verify fails only when it is read.
        let verify = [
            "verify",
            "lang/**/*.json",
            "--source-locale",
            "en",
            "--missing-keys",
        ];
        let output = run(&verify, flags);
        assert_eq!(
            output.status.success(),
            !follows,
            "verify {flags:?}: {output:?}"
        );
    }
}

#[cfg(unix)]
#[test]
fn ignored_folders_are_not_entered() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    for package in ["a", "b"] {
        let folder = root.join("packages").join(package);
        std::fs::create_dir_all(folder.join("node_modules")).unwrap();
        std::fs::write(
            folder.join("app.ts"),
            format!("intl.formatMessage({{id: '{package}', defaultMessage: 'Hi'}});"),
        )
        .unwrap();
    }
    // Two packages that depend on each other, the way pnpm links them.
    for (package, dependency) in [("a", "b"), ("b", "a")] {
        std::os::unix::fs::symlink(
            root.join("packages").join(dependency),
            root.join("packages")
                .join(package)
                .join("node_modules")
                .join(dependency),
        )
        .unwrap();
    }

    let binary = std::fs::canonicalize(std::env::var("FORMATJS_TEST_CLI").unwrap()).unwrap();
    let run = |ignore: &str| {
        Command::new(&binary)
            .args([
                "extract",
                "packages/**/*.ts",
                "--throws",
                "--ignore",
                ignore,
            ])
            .current_dir(root)
            .output()
            .unwrap()
    };
    // Entering node_modules ends in a symlink loop, which --throws reports.
    for ignore in ["**/node_modules/**", "packages/*/node_modules/**"] {
        let output = run(ignore);
        assert!(output.status.success(), "{ignore}: {output:?}");
        let messages: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(messages.as_object().unwrap().len(), 2, "{ignore}");
    }
    // These patterns leave some files below the folder in, so it is still read.
    for ignore in ["**/node_modules/**/*.js", "!**/node_modules/**"] {
        assert!(!run(ignore).status.success(), "{ignore}");
    }
}

#[cfg(unix)]
#[test]
fn root_ignored_folders_handle_relative_patterns() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    std::fs::create_dir_all(root.join("node_modules")).unwrap();
    std::fs::write(
        root.join("app.ts"),
        "intl.formatMessage({id: 'root', defaultMessage: 'Hi'});",
    )
    .unwrap();
    // Symlink loop inside top-level node_modules; entering it causes --throws to fail.
    std::os::unix::fs::symlink(root, root.join("node_modules").join("loop")).unwrap();

    let binary = std::fs::canonicalize(std::env::var("FORMATJS_TEST_CLI").unwrap()).unwrap();
    let run = |ignore: &str| {
        Command::new(&binary)
            .args(["extract", "**/*.ts", "--throws", "--ignore", ignore])
            .current_dir(root)
            .output()
            .unwrap()
    };

    for ignore in ["**/node_modules/**", "node_modules/**", "./node_modules/**"] {
        let output = run(ignore);
        assert!(output.status.success(), "{ignore}: {output:?}");
        let messages: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(messages.as_object().unwrap().len(), 1, "{ignore}");
    }
    for ignore in [
        "!**/node_modules/**",
        "**/node_modules/**/*.js",
        "node_modules/*",
        "**/*.d.ts",
    ] {
        assert!(!run(ignore).status.success(), "{ignore}");
    }
}

#[cfg(unix)]
#[test]
fn verify_does_not_enter_ignored_folders() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();

    // Build a 20-package symlink DAG (p{i}/node_modules/p{j} -> ../../p{j} for i < j).
    // There are no cycles, so without directory pruning WalkDir visits 2^20 paths.
    let package_count = 20;
    for i in 0..package_count {
        std::fs::create_dir_all(root.join(format!("packages/p{i}/node_modules"))).unwrap();
    }
    for i in 0..package_count {
        for j in (i + 1)..package_count {
            std::os::unix::fs::symlink(
                format!("../../p{j}"),
                root.join(format!("packages/p{i}/node_modules/p{j}")),
            )
            .unwrap();
        }
    }

    // Invalid JSON inside node_modules must be ignored; real catalogs must be verified.
    std::fs::create_dir_all(root.join("packages/p0/node_modules/bad")).unwrap();
    std::fs::write(
        root.join("packages/p0/node_modules/bad/de.json"),
        "not valid json",
    )
    .unwrap();
    std::fs::write(root.join("packages/p0/en.json"), r#"{"hello":"Hello"}"#).unwrap();
    std::fs::write(root.join("packages/p19/fr.json"), r#"{"hello":"Bonjour"}"#).unwrap();

    let binary = std::fs::canonicalize(std::env::var("FORMATJS_TEST_CLI").unwrap()).unwrap();
    let run_verify = || {
        Command::new(&binary)
            .args([
                "verify",
                "packages/**/*.json",
                "--source-locale",
                "en",
                "--missing-keys",
                "--extra-keys",
                "--structural-equality",
                "--ignore",
                "**/node_modules/**",
            ])
            .current_dir(root)
            .output()
            .unwrap()
    };

    let output = run_verify();
    assert!(output.status.success(), "{output:?}");

    // Confirm real translation files were actually read and checked.
    std::fs::write(root.join("packages/p19/fr.json"), "{}").unwrap();
    let output = run_verify();
    assert!(!output.status.success(), "{output:?}");
}

#[test]
fn compile_globs_without_a_folder_match_the_current_directory() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    std::fs::create_dir(root.join("app")).unwrap();
    for (file, message) in [("en.json", "root"), ("app/en.json", "nested")] {
        std::fs::write(
            root.join(file),
            format!(r#"{{"id":{{"defaultMessage":"{message}"}}}}"#),
        )
        .unwrap();
    }

    // Absolute because the commands below run from the temp directory.
    let binary = std::fs::canonicalize(std::env::var("FORMATJS_TEST_CLI").unwrap()).unwrap();
    for (pattern, expected) in [
        ("*.json", "root"),
        ("{en,fr}.json", "root"),
        ("./*.json", "root"),
        ("*/en.json", "nested"),
    ] {
        let output = Command::new(&binary)
            .args(["compile", pattern])
            .current_dir(root)
            .output()
            .unwrap();
        assert!(output.status.success(), "{pattern}: {output:?}");
        let messages: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(messages, serde_json::json!({"id": expected}), "{pattern}");
    }
}
