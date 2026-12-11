use yaml_lint_core::Linter;

#[test]
fn non_ascii_block_scalar_does_not_panic_in_directive_scanner() {
    let source = include_str!("fixtures/regressions/non_ascii_block_scalar.yaml");
    let problems = Linter::with_defaults()
        .lint_string(source)
        .expect("linting must not fail");

    assert!(problems.is_empty(), "unexpected diagnostics: {problems:?}");
}

#[test]
fn non_ascii_block_scalar_variants_do_not_panic() {
    let variants = [
        "---\nkey: |\n  привет мир это длинная строка\n# comment\n",
        "---\nkey: >\n  привет мир это длинная строка\n# comment\n",
        "---\nlist:\n  - |\n      привет мир это длинная строка\n# comment\n",
        "---\r\nkey: |\r\n  привет мир это длинная строка\r\n# comment\r\n",
        "---\nkey: |\n  привет мир это длинная строка\n# yamllint disable-line rule:trailing-spaces\n",
    ];

    for source in variants {
        let problems = Linter::with_defaults()
            .lint_string(source)
            .expect("linting must not fail");
        // The exact diagnostics are covered by the Python oracle; this test
        // only guards the UTF-8 byte/char offset regression.
        let _ = problems;
    }
}

#[test]
fn non_ascii_block_scalar_with_disable_line_keeps_positions() {
    let source = concat!(
        "---\n",
        "key: |\n",
        "  привет мир это длинная строка\n",
        "# yamllint disable-line rule:comments\n",
        "next: value  #bad comment\n",
    );

    let problems = Linter::with_defaults()
        .lint_string(source)
        .expect("linting must not fail");

    assert!(
        problems.iter().all(|problem| problem.rule != "comments"),
        "disable-line must suppress the comments rule: {problems:?}"
    );
}
