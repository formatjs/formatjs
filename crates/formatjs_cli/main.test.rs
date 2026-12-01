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
fn extract_check_reports_stale_and_missing_catalogs_without_writing() {
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("src/index.tsx");
    let catalog = directory.path().join("lang/en.json");
    std::fs::create_dir_all(source.parent().unwrap()).unwrap();
    std::fs::write(
        &source,
        "defineMessage({id: 'greeting', defaultMessage: 'Hello'});",
    )
    .unwrap();

    let run_check = || {
        std::process::Command::new(std::env::var("FORMATJS_TEST_CLI").unwrap())
            .arg("extract")
            .arg(&source)
            .args([
                "--id-interpolation-pattern",
                "[sha512:contenthash:base64:6]",
            ])
            .arg("--out-file")
            .arg(&catalog)
            .arg("--check")
            .output()
            .unwrap()
    };

    // Missing catalog: reported as stale, and --check must not create the file.
    let output = run_check();
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("does not exist"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!catalog.exists());

    // Write the catalog with a regular extraction, then --check must succeed and leave it byte-identical.
    let written = std::process::Command::new(std::env::var("FORMATJS_TEST_CLI").unwrap())
        .arg("extract")
        .arg(&source)
        .args([
            "--id-interpolation-pattern",
            "[sha512:contenthash:base64:6]",
        ])
        .arg("--out-file")
        .arg(&catalog)
        .output()
        .unwrap();
    assert!(
        written.status.success(),
        "{}",
        String::from_utf8_lossy(&written.stderr)
    );
    let up_to_date = std::fs::read(&catalog).unwrap();

    let output = run_check();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(std::fs::read(&catalog).unwrap(), up_to_date);

    // Adding a message makes the catalog stale, and --check still must not rewrite it.
    std::fs::write(
        &source,
        "defineMessage({id: 'greeting', defaultMessage: 'Hello'});\n\
         defineMessage({id: 'farewell', defaultMessage: 'Bye'});",
    )
    .unwrap();
    let output = run_check();
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("is not up to date"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(std::fs::read(&catalog).unwrap(), up_to_date);

    // Regenerating brings it back in sync.
    let rewritten = std::process::Command::new(std::env::var("FORMATJS_TEST_CLI").unwrap())
        .arg("extract")
        .arg(&source)
        .args([
            "--id-interpolation-pattern",
            "[sha512:contenthash:base64:6]",
        ])
        .arg("--out-file")
        .arg(&catalog)
        .output()
        .unwrap();
    assert!(rewritten.status.success());
    assert!(run_check().status.success());
    assert_ne!(std::fs::read(&catalog).unwrap(), up_to_date);
}
