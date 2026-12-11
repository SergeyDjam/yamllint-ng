# Upstream

`yamllint-ng` is a fork of [`hiromaily/yaml-lint-rs`](https://github.com/hiromaily/yaml-lint-rs).

| Field | Value |
|---|---|
| Upstream version | 0.4.0 |
| Upstream commit | `b31d4c3` |
| Fork date | 2026-12-11 |
| Upstream license | MIT |
| Upstream audit | yamllint 1.38.0 rule/syntax fixtures (992/992 with `en_US.UTF-8`) |

## Merge policy

- Keep the upstream `core/` and `cli/` layout to make merges manageable.
- Keep changes thematic: panic fix, directives, config, CLI, IO, output.
- Do not rewrite the 23 rule implementations unless an upstream fixture fails.
- After every merge, run:
  - `cargo test --workspace`
  - `python3 tests/audit_yamllint.py target/release/yamllint <yamllint-v1.38.0>`
  - the real-world panic corpus (`BASELINE-AUDIT.md`)

## License

The upstream MIT license and copyright are preserved in `LICENSE` and `NOTICE`.
