use std::process::Command;

#[test]
fn version_flags_print_yamllint_binary_name() {
    for flag in ["-V", "-v", "--version"] {
        let output = Command::new(env!("CARGO_BIN_EXE_yamllint-ng"))
            .arg(flag)
            .output()
            .expect("run yamllint");

        assert!(output.status.success(), "{flag} failed");
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            stdout.starts_with("yamllint-ng "),
            "{flag} produced {stdout:?}"
        );
        assert!(stdout.contains(env!("CARGO_PKG_VERSION")));
    }
}
