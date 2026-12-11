# Baseline audit: `hiromaily/yaml-lint-rs` 0.4.0 против Python yamllint 1.38.0

Дата: 2026-12-11  
Решение: **берём `hiromaily/yaml-lint-rs` 0.4.0 (MIT) за базу `yamllint-ng`**, доводим до полного CLI/config/IO-контракта Python yamllint 1.38.0.

> **Статус 0.4.1 (2026-12-11).** P0-1 исправлен: 0 паник на 2428 реальных YAML,
> регрессионный тест добавлен, бинарник переименован в `yamllint-ng`, release CI
> собирает Linux x86_64/aarch64/riscv64 glibc+musl. Все шесть целей собраны
> через cross + rust-musl-cross, добавлен scratch-образ и публикация
> в GHCR/Gitea/Forgejo. Остальные P0 из этого аудита ещё в работе.

---

## 1. Итог

| Вопрос | Ответ |
|---|---|
| Основа актуальна? | Да: 0.4.0 от 2026-11-27, commit `b31d4c3`, Rust 1.100, MIT |
| Правила совпадают? | Да: в нашем окружении **988/988** сравнённых фикстур v1.38.0; 4 key-ordering fixture с `en_US.UTF-8` пропущены из-за отсутствия locale. С установленной локалью проект заявляет **992/992** |
| Синтаксис совпадает? | На официальных syntax-фикстурах 10/10; на YAML 1.2 spec examples есть расхождения в сообщениях/позициях |
| Реальный корпус | 289/300 exact в случайной выборке; 5 паник и 6 non-panic diff |
| Можно брать как есть? | Нет: **43 из 2410 реальных YAML-файлов паникуют**; отсутствуют блочные директивы, stdin, часть CLI, UTF-16/32, строгая валидация конфига |
| Что делать? | Форк + hardening: сначала убрать паники, затем закрыть CLI/config/directives/encoding gaps, сохранив 992/992 |

Ключевой вывод: это лучшая база из доступных Rust-реализаций, но не production-ready. Ошибки сосредоточены не в правилах, а в обвязке: директивах, CLI, конфиге, кодировках и выводе.

---

## 2. Методика

1. Собран `yaml-lint-rs` 0.4.0 (`cargo build --release`, Rust 1.100.0).
2. Запущен официальный аудит проекта `tests/audit_yamllint.py` против `adrienverge/yamllint` v1.38.0:
   - 226 upstream-тестов, 2 skipped в нашем окружении;
   - сравнено **988** фикстур; 4 key-ordering fixture требуют `en_US.UTF-8` и были skipped, потому что в контейнере нет locale-данных;
   - сравнение location/severity/message.
3. Независимые проверки:
   - 132 файла `tests/yaml-1.2-spec-examples` из upstream;
   - 300 случайных реальных YAML из рабочих проектов;
   - полный корпус 2410 YAML-файлов на паники;
   - точечные CLI/config/directives/encoding-кейсы.
4. Python-oracle запускался из исходников v1.38.0 с PyYAML 6.0.3 и pathspec 1.1.1.

---

## 3. Что уже сделано хорошо

### 3.1. Правила

- Все 23 правила зарегистрированы и реализованы.
- Официальный аудит: **988/988** сравнённых совпадений по location/severity/message; 4 locale-фикстуры key-ordering требуют `en_US.UTF-8` и в этом окружении пропущены. Документация проекта заявляет 992/992.
- Поддержаны `extends: default/relaxed/файл`, `yaml-files`, `ignore`, `ignore-from-file`, per-rule `ignore`, `locale` (Linux/macOS), большинство опций правил.
- `document-start`, `document-end`, `indentation`, `quoted-strings`, `truthy`, `key-ordering` и остальные проходят upstream-фикстуры.

### 3.2. Frontend

- Собственный vendored `yaml-rust2 0.13.2` с патчами:
  - outdented flow closers;
  - quoted continuations;
  - explicit start marker после `...`;
  - terminal tabs;
  - syntax diagnostics.
- Это главная ценность форка: без неё 992/992 недостижимы.

### 3.3. Конфигурация

- `extends` работает для `default`, `relaxed` и файлов.
- `yaml-files`, `ignore`, `ignore-from-file` работают на проверенных кейсах.
- `locale` работает на Linux/macOS.
- UTF-16/32 **конфигов и ignore-файлов** поддерживается.
- Per-rule `ignore` и `level` поддерживаются.

### 3.4. CLI/производительность

- Рекурсивный обход, параллельная обработка (`-j`), `--list-files`, `--strict`, форматы `standard`/`colored`/`parsable`, JSON (расширение).
- `parsable` совпадает с Python байт-в-байт (без учёта summary в stderr).
- Есть `--fix`/`--dry-run` (расширения), которых нет в Python.

---

## 4. Ошибки P0 (блокируют использование как замены)

### P0-1. Паники на реальных файлах

**Факт:** 43 из 2410 YAML-файлов (1,8%) завершаются с panic.

```text
thread 'main' panicked at core/src/rules/directives.rs:96:71:
index out of bounds: the len is 6812 but the index is 6826
```

**Причина:** `non_comment_ranges()` строит `offsets` по `char_indices()`, а затем индексирует его значением `scanner.mark().index()`. На не-ASCII содержимом индекс выходит за границы `offsets` (len = число символов + 1, index может быть больше).

**Где:** `core/src/rules/directives.rs:88-96`, вызывается из `empty_lines.rs` через `directives::collect`.

**Влияние:** любой CI на реальном репозитории с кириллицей/эмодзи и комментариями может упасть. Это критично.

**Что делать:** заменить прямую индексацию на безопасное отображение `char index -> byte offset` с проверкой границ; добавить regression-тесты на все 43 файла и fuzz.

**Исправлено в 0.4.1:** сканер больше не считает `mark.index`/`mark.col` в байтах для block scalar, `directives.rs` и `quoted_strings.rs` используют безопасные `get`-lookup. Добавлены fixture и тесты `core/tests/directive_regressions.rs`; на 2428 файлах — 0 паник, официальный аудит 988/988 (4 locale-фикстуры skipped).

### P0-2. Блочные директивы не реализованы

Поддерживается только `# yamllint disable-line rule:<id>` (один rule).

Не поддерживаются:

- `# yamllint disable` (все правила);
- `# yamllint disable rule:a rule:b` (несколько правил);
- `# yamllint enable` / `enable rule:...`;
- `# yamllint disable-line` без rule;
- `# yamllint disable-file`;
- inline `# yamllint disable rule:...`.

Проверка:

```yaml
---
# yamllint disable rule:truthy
a: yes
b: no
```

Python: чисто. Rust: две diagnostics `truthy`.

Дополнительно `# yamllint disable-line` без rule и с двумя rule не работают. Это ломает реальные конфиги, где директивы используются массово.

**Где:** `core/src/rules/directives.rs:32-50` — `collect()` ищет только `disable-line` и ровно один `rule:`.

### P0-3. UTF-8 BOM и UTF-16/32 YAML не читаются

- UTF-8 BOM: Rust выдаёт `syntax error: mapping values are not allowed here`; Python — чисто.
- UTF-16/32: `Failed to read file: stream did not contain valid UTF-8`.

**Где:** `core/src/linter.rs:31` и `cli/src/main.rs:235` используют `read_to_string`; декодер есть только для конфигов (`read_config_text`).

**Влияние:** файлы, сохранённые Windows-редакторами/IDE, ломаются.

### P0-4. Валидация конфига молча пропускает ошибки

Проверено:

| Конфиг | Python | Rust 0.4.0 |
|---|---|---|
| `rules: {no-such: enable}` | exit 255, `no such rule` | exit 0, правило игнорируется |
| `line-length: {maxx: 80}` | exit 255, unknown option | exit 0, опция игнорируется |
| `line-length: {max: "80"}` | exit 255, should be int | exit 0, default 80 |
| корень `[]` | exit 255, not a mapping | exit 0, default preset |
| `rules: [line-length]` | exit 255, rules should be mapping | exit 0, default preset |

При этом часть правил валидируется строго (`anchors` с `deny_unknown_fields`), часть — нет. Поведение непредсказуемо.

### P0-5. `-d` имеет другой смысл, `-c` и `-d` не взаимоисключающи

- Python: `-d/--config-data` — YAML-строка или preset name.
- Rust: `-d/--preset` — только `default`/`relaxed`.
- `-d "{extends: default}"` в Rust: `Error: Unknown preset`.
- `-c a.yml -d relaxed`: Python — ошибка аргументов; Rust — молча использует `-c`.

### P0-6. Нет stdin

`yamllint-ng -` в Rust: `Warning: - is neither a file nor a directory`, exit 1. Python читает stdin.

### P0-7. Нет части CLI

| Python | Rust 0.4.0 |
|---|---|
| `-v/--version` | нет (`-V`/`--version`) |
| `-s/--strict` | только `--strict` |
| `--no-warnings` | нет |
| `-f github` | нет |
| `-f auto` | нет |
| `-` stdin | нет |
| `-d` config-data | не тот смысл |
| exit code 255 при ошибке файла/конфига | 1 |

### P0-8. Автопоиск конфига не совпадает

- Нет `YAMLLINT_CONFIG_FILE`.
- Нет `$XDG_CONFIG_HOME/yamllint/config`.
- Нет остановки поиска на `$HOME` (идёт до корня FS).
- Порядок `.yml`/`.yaml` обратный Python: Python `.yamllint` → `.yaml` → `.yml`; Rust `.yamllint` → `.yml` → `.yaml`.
- При наличии обоих `.yaml` и `.yml` выбирается другой файл.

### P0-9. Валидация значений строже Python

Rust отклоняет конфиги, которые Python принимает:

- `indentation.spaces: 0`;
- `indentation.spaces: 17`;
- `line-length.max: 0`.

Python принимает и работает (max 0 → каждая непустая строка слишком длинная). Это ломает совместимость конфигов.

### P0-10. Вывод не байт-в-байт

- `standard`: строки совпадают, но Python печатает пустую строку после файла; Rust — нет.
- Rust печатает summary `Found N problem(s)...` в stderr; Python не печатает.
- `colored`: другие ANSI-коды (bold vs underline, нет dim координат, trailing space у level), другой порядок/формат.
- `parsable`: совпадает.

### P0-11. Symlink-каталоги обходятся

Rust использует `WalkDir::follow_links(true)` (`cli/src/main.rs:361`), Python `os.walk` по умолчанию не следует symlink-каталогам. На реальных монорепо это даёт лишние файлы/дубли.

### P0-12. Syntax/edge-поведение расходится на 37/132 spec examples

Официальные syntax-фикстуры 10/10, но YAML 1.2 spec examples дают 95/132 exact (72,0%). Основные категории:

- другие сообщения syntax error (`unexpected character: '@'` vs `found character '@'...`);
- неверные позиции для `\t`, unknown escape, duplicate directives;
- `document-start` для файла, начинающегося с block scalar/комментария, сообщается на строке 2/3 вместо 1;
- лишние/пропущенные `comments`, `comments-indentation`, `brackets` в malformed flow;
- разные сообщения для duplicate tag handle.

Это не блокирует 992/992, но нужно для «максимально соответствует Python».

---

## 5. Ошибки P1 (важные, но не блокирующие)

| Проблема | Детали |
|---|---|
| `disable-line` только один rule | нет `rule:a rule:b`, нет директивы без rule |
| `locale` только Linux/macOS | на Windows Python locale работает, Rust возвращает ошибку |
| `--list-files` порядок | зависит от WalkDir; нужен дифференциальный тест |
| `ignore`/`ignore-from-file` семантика | проверены базовые кейсы; нужен полный pathspec-diff |
| `extends` относительный путь | работает, нужен тест на вложенные/циклические конфиги |
| ошибки чтения файла | exit 1 вместо 255, другой текст |
| `--fix`/JSON/`--jobs`/`--color` | расширения; не должны влиять на default parity |
| summary в stderr | ломает snapshot-тесты и машинный вывод |
| цветной вывод | другие ANSI-коды |
| `document-start` на block scalar | неверная строка |
| `comments`/`comments-indentation` edge cases | расхождения на spec examples |
| `docs/project-summary.md` устарел | говорит про 0.2.0 и 13 правил вместо 0.4.0 и 23 |

---

## 6. Матрица CLI

| Возможность | Python 1.38 | Rust 0.4.0 | Статус |
|---|---|---|---|
| Файлы/каталоги | да | да | ✅ |
| Рекурсия | да | да | ✅ |
| stdin `-` | да | нет | ❌ |
| `-c/--config-file` | да | да | ✅ |
| `-d/--config-data` | да | `--preset` | ❌ |
| `--list-files` | да | да | ✅ |
| `-f parsable` | да | да | ✅ |
| `-f standard` | да | да, без пустой строки | ⚠️ |
| `-f colored` | да | да, другие ANSI | ⚠️ |
| `-f github` | да | нет | ❌ |
| `-f auto` | да | нет | ❌ |
| `-s/--strict` | да | только `--strict` | ⚠️ |
| `--no-warnings` | да | нет | ❌ |
| `-v/--version` | да | `-V` | ❌ |
| exit 0/1/2 | да | да | ✅ |
| exit 255 при ошибке | да | 1 | ❌ |
| `--fix`, `-j`, `--color`, JSON | нет | да | ➕ |

---

## 7. Матрица конфигурации

| Возможность | Python 1.38 | Rust 0.4.0 | Статус |
|---|---|---|---|
| `.yamllint` | да | да | ✅ |
| `.yamllint.yaml` / `.yml` | да | да, другой приоритет | ⚠️ |
| Поиск до `$HOME`/root | да | только до root | ❌ |
| `YAMLLINT_CONFIG_FILE` | да | нет | ❌ |
| XDG config | да | нет | ❌ |
| `extends: default/relaxed/файл` | да | да | ✅ |
| `ignore` | да | да | ✅/⚠️ |
| `ignore-from-file` | да | да | ✅/⚠️ |
| `yaml-files` | да | да | ✅ |
| `locale` | да | Linux/macOS | ⚠️ |
| per-rule `ignore` | да | да | ✅/⚠️ |
| `-d` YAML-строка | да | нет | ❌ |
| unknown rule | ошибка | молча игнор | ❌ |
| unknown option | ошибка | зависит от правила | ❌ |
| неверный тип | ошибка | часто default | ❌ |
| root не mapping | ошибка | молча default | ❌ |
| `rules` не mapping | ошибка | молча default | ❌ |
| `spaces: 0/17`, `max: 0` | принимает | отклоняет | ❌ |
| UTF-16/32 конфиг | да | да | ✅ |

---

## 8. Матрица директив

| Директива | Python | Rust 0.4.0 |
|---|---|---|
| `disable-line rule:x` | да | да |
| `disable-line` (все) | да | нет |
| `disable-line rule:a rule:b` | да | нет |
| `disable rule:x` | да | нет |
| `disable` (все) | да | нет |
| `enable rule:x` | да | нет |
| `enable` (все) | да | нет |
| `disable-file` | да | нет |
| inline `disable` | да | нет |

---

## 9. Что делать в `yamllint-ng`

### 9.1. Стратегия

1. Форк `hiromaily/yaml-lint-rs` 0.4.0, commit `b31d4c3`, MIT.
2. Сохранить vendored `yaml-rust2` и 992/992 как регрессионный gate.
3. Сначала P0-1 (паники), затем P0-2…P0-12.
4. Расширения (`--fix`, JSON, `--jobs`, `--color`) оставить, но вынести за явные флаги и не менять default-поведение.
5. Добавить полный oracle-harness: 992 правила + config/CLI/encoding/directives + реальный корпус.

### 9.2. Что оставить

- `core/src/yaml_rust2` (scanner/parser) — с патчами, но с аудитом.
- 23 правила и их опции.
- `Linter`, `RuleRegistry`, `Config` — как основу.
- `PathPatterns` — после diff-тестов.
- `parsable` formatter.
- `--fix`/JSON/`--jobs` — как расширения.

### 9.3. Что переписать/добавить

| Компонент | Действие |
|---|---|
| `directives.rs` | переписать: все 4 директивы, несколько rule, all-rules, inline/block, disable-file |
| `cli` | добавить stdin, `-v`, `-s`, `--no-warnings`, `-f github/auto`, `-d` config-data, взаимоисключения |
| `config` | строгая валидация, env/XDG, home stop, приоритет `.yaml`/`.yml`, убрать лишние ограничения |
| `linter`/IO | декодирование UTF-8/16/32 для YAML-файлов, BOM, stdin |
| `output` | точные `standard`/`colored`, github, пустая строка, без summary по умолчанию |
| file discovery | symlink policy как Python, порядок, ошибки |
| syntax | добить сообщения/позиции на spec examples |
| document-start | позиция 1:1 для block scalar/comment |
| tests | добавить 43 panic-файла, CLI/config/directives/encoding, spec examples |

### 9.4. Порядок работ

1. **P0-1**: panic fix + fuzz + 2410 corpus gate.
2. **P0-2**: directives (все формы) + upstream tests.
3. **P0-3**: encoding/IO + BOM.
4. **P0-4/5/8/9**: config validation/discovery/CLI.
5. **P0-6/7/10/11**: stdin, CLI flags, output, symlinks.
6. **P0-12**: syntax/message/position parity.
7. **P1**: corpus diff, locale Windows, list-files order, ignore pathspec.
8. **Release**: 992/992 + full CLI/config/directives + 0 panic + 0 false positive.

---

## 10. Acceptance gates для форка

| Gate | Критерий |
|---|---|
| Rules | 992/992 official fixtures в CI с `en_US.UTF-8`; 988/988 в окружении без locale |
| Panics | 0 на 2410 реальных файлах и fuzz |
| Directives | все формы Python |
| CLI | все флаги/exit codes Python, stdin |
| Config | все источники, валидация, `-d` |
| Encoding | UTF-8/16/32 + BOM |
| Output | `parsable`/`standard`/`colored`/`github`/`auto` |
| Real corpus | 0 false positive на py-clean |
| Spec examples | ≥ 130/132 exact (остальное — documented divergence) |
| Performance | не медленнее Python, ≥10× в типовом случае |

---

## 11. Артефакты аудита

- [`baseline/panic-files.txt`](baseline/panic-files.txt) — 43 файла, падавших на базе.
- [`baseline/spec-example-diffs.txt`](baseline/spec-example-diffs.txt) — расхождения на 132 YAML 1.2 spec examples.
- [`baseline/after-0.4.1-audit.txt`](baseline/after-0.4.1-audit.txt) — официальный аудит после фикса (988/988, 4 locale skipped).
- [`baseline/after-0.4.1-panics.txt`](baseline/after-0.4.1-panics.txt) — 0 паник на 2428 файлах.

## 12. Воспроизведение

```bash
# База
git clone https://github.com/hiromaily/yaml-lint-rs.git
cd yaml-lint-rs
cargo build --release

# Официальный аудит
python3 tests/audit_yamllint.py target/release/yamllint-ng /path/to/yamllint-v1.38.0

# Паники
python3 all_panics.py   # 43/2410

# CLI/config/directives
python3 feature_audit.py
```

Ключевые файлы бага:

- `core/src/rules/directives.rs:88-96` — panic;
- `core/src/rules/directives.rs:32-50` — только `disable-line`;
- `core/src/linter.rs:31` — `read_to_string`;
- `cli/src/main.rs:34-70` — CLI-флаги;
- `cli/src/main.rs:322-346` — `-d` как preset;
- `cli/src/main.rs:348-390` — file discovery, `follow_links(true)`;
- `core/src/config.rs:897-915` — поиск конфига;
- `core/src/config.rs:312-315` — запрет `max: 0`;
- `core/src/rules/document_start.rs:66-97` — позиция `document-start`.
