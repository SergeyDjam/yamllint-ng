# yamllint-ng

Rust-реализация YAML-линтера, поведенчески совместимая с Python `yamllint` 1.38.0.

База: форк [`hiromaily/yaml-lint-rs`](https://github.com/hiromaily/yaml-lint-rs) 0.4.0 (MIT, commit `b31d4c3`). Основной бинарник — `yamllint-ng`; `-v`, `-V` и `--version` печатают версию. В release-архивах есть symlink `yamllint` для совместимости.

## Статус

| Что | Статус |
|---|---|
| 23 правила yamllint | ✅ |
| Официальный аудит правил | ✅ 992/992 с `en_US.UTF-8` (988/988 в контейнере без locale) |
| Паника `directives.rs:96` | ✅ исправлена; 0 паник на 2428 реальных YAML |
| Release CI: Linux glibc/musl | ✅ x86_64, aarch64, riscv64 через cross + rust-musl-cross |
| Docker scratch + static musl | ✅ `Dockerfile` |
| GHCR + Gitea/Forgejo packages | ✅ workflow + секреты |
| Полный CLI/config/directives parity | 🚧 по плану в `openspec/` |

## Быстрый старт

```bash
cargo build --release
./target/release/yamllint-ng -V
./target/release/yamllint-ng config.yaml
```

Требуется Rust 1.95+. Для кросс-сборок используются `cross-rs` (glibc) и `rust-musl-cross` (static musl).

## Docker

Образ собирается `FROM scratch` из статического musl-бинарника.

```bash
# GHCR
docker run --rm -v "$PWD:/work" -w /work \
  ghcr.io/<owner>/<repo>:latest --version

docker run --rm -v "$PWD:/work" -w /work \
  ghcr.io/<owner>/<repo>:latest file.yaml

# Gitea/Forgejo registry
docker run --rm -v "$PWD:/work" -w /work \
  git.example.com/<owner>/<repo>:latest file.yaml
```

Теги: версия без `v` и `latest`.

### Секреты для Gitea/Forgejo

В настройках GitHub-репозитория:

| Secret | Назначение |
|---|---|
| `GITEA_REGISTRY` | host registry, например `git.example.com` (без `https://`) |
| `GITEA_USERNAME` | пользователь registry |
| `GITEA_TOKEN` | token с правом `write:package` |

Если `GITEA_REGISTRY` не задан, публикация идёт только в GHCR.

## CI

`.github/workflows/ci.yml` запускается на push в любую ветку (включая `main` и `master`), на pull request и вручную:

- `cargo fmt --check`;
- `cargo clippy -D warnings`;
- `cargo test` (debug + release);
- `cargo check` и MSRV 1.95.0;
- parity-аудит против yamllint 1.38.0;
- release-сборка и smoke-тесты бинарника.

Push в ветку запускает только проверки, без релиза и без контейнеров.

## Release

Тег `v*` запускает `.github/workflows/release.yml`. Перед сборкой вызывается тот же CI-workflow, поэтому тег запускает все проверки + релиз:

| Артефакт | Target | libc |
|---|---|---|
| `linux-x86_64-gnu` | `x86_64-unknown-linux-gnu` | glibc (cross image) |
| `linux-aarch64-gnu` | `aarch64-unknown-linux-gnu` | glibc (cross image) |
| `linux-riscv64-gnu` | `riscv64gc-unknown-linux-gnu` | glibc (cross image) |
| `linux-x86_64-musl-static` | `x86_64-unknown-linux-musl` | static musl |
| `linux-aarch64-musl-static` | `aarch64-unknown-linux-musl` | static musl |
| `linux-riscv64-musl-static` | `riscv64gc-unknown-linux-musl` | static musl |

Артефакты: `yamllint-<version>-<artifact>.tar.gz` + `.sha256`.  
Внутри архива: бинарник `yamllint-ng` и symlink’и `yamllint`, `yaml-lint`.  
Контейнеры: `linux/amd64`, `linux/arm64`, `linux/riscv64`.

## Документы

| Путь | Назначение |
|---|---|
| `ANALYSIS.md` | Анализ Python yamllint и AvnerCohen/yamllint-rs: метрики, матрица правил, repro |
| `BASELINE-AUDIT.md` | Аудит базы 0.4.0: что работает, паники, ошибки CLI/config/directives/encoding |
| `baseline/` | 43 panic-файла, расхождения на spec examples, отчёты после 0.4.1 и матрица кросс-сборок |
| `openspec/changes/establish-yamllint-ng/` | ТЗ: proposal, design, 117 задач (10 выполнено), 97 требований / 240 сценариев |

## Разработка

`Cargo.lock` **коммитится** в репозиторий: это бинарное приложение, а CI использует `--locked`.

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --workspace
python3 tests/audit_yamllint.py target/release/yamllint-ng /path/to/yamllint-v1.38.0
```

Регрессия на панику: `core/tests/directive_regressions.rs` и fixture
`core/tests/fixtures/regressions/non_ascii_block_scalar.yaml`.

## Проверка OpenSpec

```bash
openspec validate establish-yamllint-ng
```

## Следующий шаг

Паника и release/Docker-контур закрыты. Далее по плану: блочные директивы,
stdin/CLI parity, encoding/IO, строгая валидация конфига, точный вывод.
