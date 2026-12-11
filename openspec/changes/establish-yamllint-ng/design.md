# Design: establish yamllint-ng

## 1. Контекст и цели

`yamllint-ng` — Rust-линтер YAML, который должен быть поведенчески неотличим от Python `yamllint` 1.38.0 для пользователя CLI, его конфига и CI-ожиданий. Это не «вдохновлённый yamllint» проект, а совместимая реализация с публичным контрактом.

Ключевые ограничения:

- эталонное поведение определяется только oracle-прогоном Python 1.38.0;
- один статический бинарник, без Python/Java/Node-рантайма;
- поддержка Linux/macOS/Windows;
- Unicode-корректные позиции;
- отсутствие паник на произвольных входных данных;
- возможность развивать проект без автора-одиночки.

### 1.1. Базовая линия

База: `hiromaily/yaml-lint-rs` 0.4.0, commit `b31d4c3`, MIT. Она проходит официальный аудит: **992/992** в окружении с `en_US.UTF-8`; в контейнере без locale — 988/988 сравнённых, 4 key-ordering fixture skipped. Содержит все 23 правила, vendored `yaml-rust2` scanner/parser и syntax diagnostics.

Аудит базы (`BASELINE-AUDIT.md`) показал: правила и frontend пригодны, но обвязка неполна и содержит критический дефект:

- **43/2410** реальных файлов паникуют (`core/src/rules/directives.rs:96`);
- нет блочных директив (`disable`, `enable`, `disable-file`), только `disable-line rule:<one>`;
- нет stdin, `-v`, `-s`, `--no-warnings`, `-f github`, `-f auto`;
- `-d` — preset, а не config-data;
- нет UTF-8 BOM/UTF-16/32 для YAML-входа;
- конфиг молча принимает unknown rule/option/type;
- нет env/XDG-конфига и остановки на `$HOME`;
- другие ANSI-коды, лишний summary, symlink-каталоги обходятся.

Поэтому стратегия — не переписывать правила, а **сохранить 992/992 и последовательно заменить обвязку**.

## 2. Архитектура

```
┌────────────────────────────────────────────────────────────────────┐
│                         yamllint-ng (bin)                         │
│  clap → команды, флаги, stdin, список файлов, exit codes          │
└───────────────┬────────────────────────────────────────────────────┘
                │
     ┌──────────▼───────────┐      ┌───────────────────────────────┐
     │  config subsystem    │      │  file discovery subsystem     │
     │  discovery/extends   │      │  walk, yaml-files, ignore,    │
     │  validation/locale   │      │  symlinks, ordering           │
     └──────────┬───────────┘      └──────────────┬────────────────┘
                │                                  │
                └──────────────┬───────────────────┘
                               │
                    ┌──────────▼───────────┐
                    │   lint pipeline      │
                    │  per file, parallel  │
                    └──────────┬───────────┘
                               │
        ┌──────────────────────┼──────────────────────┐
        │                      │                      │
┌───────▼────────┐   ┌─────────▼─────────┐   ┌────────▼─────────┐
│  decode layer  │   │  YAML frontend    │   │  rule engine     │
│  UTF-8/16/32   │   │  scanner+parser   │   │  token/comment/  │
│  BOM, CRLF     │   │  marks, comments  │   │  line rules      │
└───────┬────────┘   └─────────┬─────────┘   └────────┬─────────┘
        │                      │                      │
        └──────────────────────┼──────────────────────┘
                               │
                    ┌──────────▼───────────┐
                    │  diagnostics model   │
                    │  level/rule/message  │
                    │  ordering, directives│
                    └──────────┬───────────┘
                               │
                    ┌──────────▼───────────┐
                    │  output formatters   │
                    │  standard/colored/   │
                    │  parsable/github     │
                    └──────────────────────┘
```

### 2.1. Workspace

Форк сохраняет структуру upstream, чтобы облегчить merge:

```
yamllint-ng/
├── core/                     # форк yaml-lint-core
│   ├── src/
│   │   ├── config.rs         # переписать под полный контракт
│   │   ├── linter.rs         # добавить decode/IO
│   │   ├── syntax.rs         # сохранить, добить edge cases
│   │   ├── rules/
│   │   │   ├── directives.rs # переписать (P0-1/P0-2)
│   │   │   └── ...           # 23 правила — сохранить
│   │   ├── output/           # переписать под Python-форматы
│   │   └── yaml_rust2/       # vendored scanner/parser — сохранить
│   └── tests/
├── cli/                      # форк yaml-lint, переименовать в yamllint-ng
│   └── src/main.rs           # CLI, discovery, exit codes
├── tests/
│   ├── audit_yamllint.py     # oracle replay 992
│   ├── corpus/               # реальный корпус + 43 panic-файла
│   └── fuzz/                 # cargo-fuzz targets
├── xtask/                    # gen-fixtures, audit, bench, release
├── docs/
│   ├── compatibility.md
│   ├── divergences.md
│   └── migration.md
├── BASELINE-AUDIT.md
└── openspec/
```

Отдельные crates `yamllint-config`/`yamllint-yaml` не создаются: это усложнит merge с upstream. Конфиг остаётся в `core::config`, frontend — в `core::yaml_rust2`; границы держатся модулями и трейтами.

`yamllint-core` не зависит от CLI и может использоваться как библиотека. `yamllint-config` не зависит от правил, но предоставляет typed-конфиг. `yamllint-cli` — тонкий слой.

### 2.2. Поток обработки файла

1. CLI формирует список файлов (с учётом `yaml-files`, `ignore`, symlink policy).
2. Для каждого файла читаются байты.
3. Decode layer определяет кодировку (BOM + эвристики UTF-8/16/32), нормализует в `String` и сохраняет mapping между byte/char/line/column.
4. Frontend сканирует документ:
   - токены с `start_mark`/`end_mark` (line, column, pointer, index);
   - комментарии, восстановленные между токенами;
   - строки, включая последнюю строку без `\n`;
   - границы документов и `%YAML`/`%TAG` директивы;
   - syntax error, если парсер не смог достроить документ.
5. Rule engine обходит события в порядке oracle:
   - token events с `prev`/`next`/`nextnext`;
   - comment events;
   - line events;
   - применяет директивы и фильтрует проблемы;
   - собирает диагностики.
6. Diagnostics сортируются/выдаются в порядке oracle; форматтер печатает.
7. Exit code вычисляется по максимальному уровню с учётом `--strict`/`--no-warnings`.

Параллелизм — только по файлам. Внутри файла обработка последовательная, чтобы сохранить порядок и семантику директив. Результаты собираются в исходном порядке файлов.

## 3. Архитектурные решения (ADR)

### ADR-0. Форк `hiromaily/yaml-lint-rs` 0.4.0, а не clean-room

**Контекст.** База уже проходит 992/992, содержит все 23 правила и patched scanner/parser. AvnerCohen несовместим архитектурно; clean-room стоит 16–22 недели.

**Решение.** Форк MIT-проекта на commit `b31d4c3`, с сохранением структуры `core/` + `cli/`, авторства и NOTICE. Переименование продукта — `yamllint-ng`, бинарник — `yamllint-ng`; библиотечные имена можно сохранить или переименовать отдельным изменением.

**Что сохраняем:** `core/src/yaml_rust2`, 23 правила, `RuleRegistry`, `Linter`, `PathPatterns`, `parsable` formatter, `--fix`/JSON/`--jobs` как расширения.

**Что заменяем:** `directives.rs`, CLI-аргументы, config validation/discovery, IO/encoding, output formatters, file discovery (symlink), edge cases syntax/document-start.

**Альтернативы.** AvnerCohen — 14–18 недель и высокая вероятность регрессий; clean-room — 16–22 недели и риск не добиться 992/992.

**Последствия.** Нужен процесс merge с upstream; изменения держим небольшими и тематическими, чтобы не конфликтовать. Любой патч, ломающий 992/992, блокируется.

### ADR-1. Oracle-first, а не docs-first

**Контекст.** Документация yamllint описывает не все тонкости: порядок проблем, точные колонки, поведение директив, CRLF, Unicode.

**Решение.** Единственный источник истины — запуск Python yamllint 1.38.0 на фикстурах и корпусе. Каждое правило имеет golden-тесты, сгенерированные oracle. CI блокирует merge при любом diff.

**Альтернативы.** Сверять только с README/docs — недостаточно; сверять с AvnerCohen — он сам не совместим.

**Последствия.** Нужен Python в CI (только test job), фикстуры и harness. Зато совместимость измерима.

### ADR-2. Frontend: patched yaml-rust2, fallback на libyaml

**Контекст.** PyYAML `BaseLoader` даёт token stream с точными marks. `yaml-rust 0.4` не даёт нужной точности и не поддерживается. `yaml-rust2` ближе, но имеет расхождения в flow/indent/ошибках.

**Решение.** Сохранить vendored `yaml-rust2` 0.13.2 с патчами из `hiromaily/yaml-lint-rs`:

- принимать outdented flow closers;
- сохранять координаты quoted continuations;
- требовать explicit start marker после explicit document end;
- диагностировать terminal tabs;
- отдавать syntax error с mark, а не молча завершать поток.

Дополнительно исправить `non_comment_ranges()`: отображение `char index → byte offset` должно быть безопасным и не выходить за границы на не-ASCII. Это P0-1 (43/2410 паник).

Если по итогам replay остаются неустранимые расхождения — заменить frontend на `unsafe-libyaml`/`libyaml-safer` за тем же интерфейсом.

**Альтернативы.** Полный clean-room scanner — дорого; `serde_yaml` — не token stream и deprecated.

**Последствия.** Локальный fork требует сопровождения. Интерфейс `TokenStream` изолирует его от остального кода.

### ADR-3. Позиции и длины — в Unicode-символах

**Контекст.** Python считает `len(str)` и колонки в символах. Rust `str::len()` — байты; `line[start..]` может паниковать на не-ASCII boundary.

**Решение.** Внутренняя модель — `char`-индексы и `LineColumn { line, column }`, где column 1-based в символах. Для срезов хранить byte offset, вычисленный по char-индексу. Все правила и formatters используют только `LineColumn`.

**Последствия.** Обязательные тесты с кириллицей, эмодзи, combining marks, табами. `line-length` считает символы, как Python.

### ADR-4. Rule engine сохраняет модель базы, parity — через oracle

**Контекст.** В Python правила делятся на token/comment/line и выполняются в потоке. В базе `yaml-lint-rs` другая модель: `Rule::check(&LintContext) -> Vec<LintProblem>`, каждое правило само сканирует контент/токены. При этом база проходит 992/992.

**Решение.** Не переписывать правила под Python-модель. Сохранить `Rule`-трейт и текущие реализации. Поведение проверять oracle-аудитом, а не совпадением внутренней архитектуры.

Директивы реализуются отдельным слоем (`directives.rs`) и применяются к уже собранным проблемам, как в базе, но с полной семантикой Python.

**Последствия.**

- Меньше риска сломать 992/992.
- Merge с upstream проще: правила не трогаем.
- Если конкретное правило расходится на edge case, портируем только его, а не весь engine.
- Порядок диагностик проверяется отдельным тестом; глобальная сортировка не должна менять oracle-порядок.

### ADR-5. Конфигурация — typed + отдельная валидация

**Контекст.** В базе уже есть typed `RuleOptions`, `extends`, `ignore`, `yaml-files`, `locale`, но валидация неполная и непоследовательная: unknown rule/option/type и невалидный корень иногда молча игнорируются, а `max: 0`/`spaces: 0` наоборот отклоняются.

**Решение.**

- Сохранить текущую модель `Config`/`RuleOptions`, не вводить новый `RawConfig`.
- Добавить строгую валидацию на входе: корень и `rules` — mapping, known rule/option, типы и допустимые значения.
- Убрать ограничения, которых нет в Python (`max: 0`, `spaces: 0/17`).
- `extends` оставить рекурсивным, добавить тесты циклов/относительных путей.
- Источники конфига и порядок поиска привести к Python; добавить env/XDG/home stop.
- Ошибки конфига — `LintError::ConfigError` с текстом и exit code Python.

**Последствия.** Меньше изменений, чем при полном rewrite, но нужно закрыть все «молчаливые» ветки и добавить дифференциальные тесты.

### ADR-6. CLI — совместимость важнее удобства

**Контекст.** В базе `yaml-lint-rs` 0.4.0 `-d` — preset, `-v` отсутствует (`-V`), нет stdin, `-s`, `--no-warnings`, `-f github/auto`; `-c` и `-d` не взаимоисключающи.

**Решение.** Повторить CLI Python 1.38.0:

- позиционные `FILE_OR_DIR`, `-` для stdin;
- `-c/--config-file`, `-d/--config-data`;
- `--list-files`;
- `-f/--format` с пятью значениями;
- `-s/--strict`, `--no-warnings`;
- `-v/--version`;
- `-h/--help`.

Дополнительные расширения (`--fix`, `--jobs`) — только с явными именами и не по умолчанию; они не должны менять поведение без флага.

### ADR-7. Форматтеры — байт-в-байт с Python

**Решение.** Реализовать `standard`, `colored`, `parsable`, `github`, `auto` как чистые функции с точными отступами, ANSI-кодами и группировкой. `auto` выбирает `github` при `GITHUB_ACTIONS`+`GITHUB_WORKFLOW`, иначе `colored` при TTY, иначе `standard`. `NO_COLOR` учитывается только если это не противоречит oracle (проверить тестом).

Учесть различия базы: в 0.4.0 `standard` не печатает пустую строку после файла и выводит summary в stderr; `colored` использует bold вместо underline и не приглушает координаты. Эти различия должны быть устранены, а JSON/`--fix`/`--jobs` остаться opt-in расширениями.

### ADR-8. Параллелизм без изменения порядка

**Решение.** `rayon` по файлам; каждый файл возвращает `FileResult`; вывод и exit code агрегируются в порядке входного списка. Прогресс — только в stderr и только при явном `--progress`; по умолчанию его нет, чтобы не ломать машинный вывод.

### ADR-9. Лицензия и происхождение кода

**Контекст.** Python yamllint — GPL-3.0; его код и тесты нельзя копировать в MIT-продукт без последствий. `hiromaily/yaml-lint-rs` — MIT.

**Решение.**

- Код `yamllint-ng` — MIT/Apache-2.0.
- Python-код не копируется; поведение воспроизводится по oracle.
- Тестовый harness с upstream-фикстурами хранится отдельно и не входит в релизные артефакты; при необходимости проект тестового harness лицензируется GPL-3.0.
- Для каждого заимствованного фрагмента — NOTICE и проверка лицензии.
- Юридическая проверка перед публикацией.

**Последствия.** Если политика запрещает GPL-фикстуры даже в тестах — генерировать собственные фикстуры из oracle-поведения (запускать Python и сохранять вход/выход), что ослабляет риск, но требует проверки.

### ADR-10. Autofix — расширение, не контракт

**Контекст.** Python yamllint не умеет `--fix`; AvnerCohen добавляет его, но ценной совместимости это не даёт и создаёт риск порчи файлов.

**Решение.** В 1.0 `--fix` отсутствует или скрыт за `--unsafe-fixes`/`--experimental-fix`, выключен по умолчанию. Основная цель — диагностика. Если функция нужна, она специфицируется отдельным change и не влияет на parity.

## 4. Модель данных

```rust
struct SourceFile {
    path: PathBuf,
    bytes: Vec<u8>,
    encoding: Encoding,
    text: String,
    line_index: LineIndex, // byte/char/line/column mapping
}

struct TokenEvent {
    kind: TokenKind,
    start: Mark,
    end: Mark,
    prev: Option<TokenId>,
    next: Option<TokenId>,
    nextnext: Option<TokenId>,
    flow_depth: usize,
    document: usize,
}

struct CommentEvent {
    line: usize,
    column: usize,
    text: String,
    inline: bool,
    token_before: Option<TokenId>,
    token_after: Option<TokenId>,
}

struct LineEvent {
    number: usize,
    start: usize,
    end: usize,
    content: String,
}

enum Problem {
    Lint { line, column, level, rule, message },
    Syntax { line, column, message },
}

struct FileResult {
    path: String,
    problems: Vec<Problem>,
    max_level: Level,
}
```

## 5. Обработка ошибок

| Ситуация | Поведение |
|---|---|
| Нечитаемый файл | сообщение в stderr, exit -1 (255), как Python |
| Ошибка конфига | сообщение в stderr, exit -1 |
| Syntax error YAML | диагностика `[error] syntax error: ... (syntax)`, continue |
| Неизвестный формат CLI | ошибка argparse-стиля, exit 2 (проверить oracle) |
| Не-UTF8 без BOM | ReaderError → syntax-подобная диагностика/ошибка, как Python |
| Пустой файл | валидный случай, без паники |
| Огромный файл | лимиты не вводятся; streaming line model |
| Битый symlink | пропуск/ошибка как Python 1.35+ |

## 6. Тестовая стратегия

### 6.1. Уровни

1. **Unit** — helpers, token model, config validation, formatters.
2. **Golden** — каждый пример из upstream rule-тестов, включая опции.
3. **Replay 992** — прогон всех фикстур v1.38.0, сравнение полного кортежа.
4. **Config/CLI** — upstream `test_config.py`, `test_cli.py`, `test_linter.py`, `test_parser.py`.
5. **Differential fuzz** — случайные YAML/конфиги, Python vs Rust, минимизация расхождений.
6. **Real corpus** — Ansible, GitHub Actions, Kubernetes, OpenAPI, Helm; py-clean ⇒ rs-clean.
7. **Cross-platform** — CRLF, не-ASCII пути, разные locale, Windows.
8. **Performance** — criterion + сравнение с Python на 1KB/100KB/1MB.

### 6.2. Harness

`yamllint-testkit`:

- `oracle` — запускает Python yamllint в изолированном venv;
- `replay` — читает JSON-описание кейсов (файл, конфиг, аргументы, ожидаемые проблемы);
- `diff` — сравнивает и печатает читаемый diff;
- `minimize` — уменьшает YAML/конфиг до минимального repro;
- `gen-fixtures` — извлекает кейсы из upstream pytest через plugin/monkeypatch;
- `audit` — агрегирует метрики по правилам и опциям.

### 6.3. Gates

Merge разрешён, только если:

- `cargo test` зелёный;
- replay 992 — 100%;
- config/CLI — 100%;
- 43 panic-файла из `BASELINE-AUDIT.md` — 0 паник;
- fuzz 1 час без паник и без diff;
- corpus — 0 false positive на py-clean;
- clippy/fmt/deny;
- benchmark не деградировал >10%.

## 7. Производительность

- Decode + scan + lint в одном проходе по файлу.
- Нулевые лишние аллокации на строках: `&str` слайсы, `SmallVec` для проблем.
- Параллелизм по файлам; для маленьких файлов — батчинг.
- Regex компилируются один раз на конфиг.
- Цель: ≥10× Python на типовом файле 1–100 КБ; память O(файл).
- Не жертвовать корректностью ради скорости: parity gate важнее.

## 8. Поставка

- GitHub Actions release workflow:
  - `cross` для glibc-целей x86_64/aarch64/riscv64;
  - `rust-musl-cross` для static musl x86_64/aarch64/riscv64;
  - единые артефакты `yamllint-<version>-linux-<arch>-<libc>.tar.gz` + `.sha256`.
- Docker: `FROM scratch`, только static musl-бинарник; multi-arch `linux/amd64`, `linux/arm64`, `linux/riscv64`.
- Публикация контейнера: `ghcr.io/<owner>/<repo>` и Gitea/Forgejo registry (`GITEA_REGISTRY`/`GITEA_USERNAME`/`GITEA_TOKEN`).
- SBOM и provenance через `docker/build-push-action`.
- man page + `--help`.
- `cargo-dist`/Homebrew/crates.io — по мере необходимости.
- `DIVERGENCES.md` и `compatibility.md` в каждом релизе.

## 9. Риски и открытые вопросы

1. **PyYAML vs yaml-rust2.** Нужен proof-of-concept replay 100–200 самых сложных фикстур до фиксации frontend.
2. **Лицензия фикстур.** Нужна юридическая консультация до первого публичного релиза.
3. **`indentation`.** Самый сложный алгоритм; budget 2–3 недели и отдельный набор golden-тестов.
4. **`quoted-strings`.** Много взаимодействий с resolver/flow; port 1:1.
5. **`key-ordering` locale.** Нужен `strcoll`-эквивалент (ICU или libc) и тесты с locale.
6. **Windows пути/CRLF.** CI с Windows обязателен с первого дня.
7. **Дрейф upstream.** Нужен процесс: Dependabot-подобный job, обновление submodule, replay, релиз.

## 10. План внедрения

1. **Baseline adoption (1 нед.)** — форк `yaml-lint-rs` 0.4.0, фиксация commit, переименование, oracle venv, replay 992, `BASELINE-AUDIT.md`, 43 panic-файла в корпус.
2. **Panic fix (0,5–1 нед.)** — P0-1: безопасное `char→byte` отображение, regression + fuzz, corpus gate.
3. **Directives (1 нед.)** — все формы `disable`/`enable`/`disable-line`/`disable-file`, multiple/all-rules, inline/block, upstream tests.
4. **Encoding + config + CLI (2–3 нед.)** — UTF-8/16/32 + BOM, stdin, `-v`/`-s`/`--no-warnings`, `-d` config-data, `-f github/auto`, env/XDG, home stop, строгая валидация.
5. **Output + discovery + syntax edges (1–2 нед.)** — точные `standard`/`colored`, github, пустая строка, без summary; symlink policy; document-start; spec-example diffs.
6. **Hardening + release (1–2 нед.)** — corpus, cross-platform, performance, packaging, docs.

Итого: **4–8 недель** при 2 инженерах, при условии, что 992/992 не ломается на каждом шаге.

Детализация — в `tasks.md`; требования — в `specs/`.
