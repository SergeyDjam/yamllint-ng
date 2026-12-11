# Анализ yamllint (Python) и yamllint-rs (Rust)

Дата анализа: 2026-12-10  
Обновление: 2026-12-11 — принято решение взять за базу `hiromaily/yaml-lint-rs` 0.4.0.  
Рабочий каталог: `/config/legacy/home/projects/yamllint-ng`

> **Решение 2026-12-11.** Вариант B принят: `yamllint-ng` строится как форк `hiromaily/yaml-lint-rs` 0.4.0 (MIT, commit `b31d4c3`). Детальный аудит базы, найденные ошибки и план доведения — в [`BASELINE-AUDIT.md`](BASELINE-AUDIT.md).
>
> **Статус 0.4.1.** Паника `directives.rs:96` исправлена; 0 паник на 2428 реальных YAML; бинарник — `yamllint-ng`; release CI собирает Linux x86_64/aarch64/riscv64 glibc+musl; добавлен scratch-образ и публикация в GHCR/Gitea/Forgejo.

---

## 1. Краткое резюме

| Вывод | Обоснование |
|---|---|
| Python-`yamllint` — зрелый эталон | v1.38.0 (2026-01-13), 3500★, 348 форков, 190 открытых issues, GPL-3.0, 23 правила, полный CLI/конфиг/кодировки, 11 тыс. строк тестов |
| `AvnerCohen/yamllint-rs` — прототип, а не drop-in замена | 0.1.4, создан 2025-11-05, последний push 2025-11-07, 5★, 2 форка, 11,8 тыс. строк; правила в основном построчные эвристики; конфиг реально применяется только к 3 из 23 правил |
| Фактическая совместимость низкая | 22/132 (16,7%) точных совпадений на YAML 1.2 spec examples; 113/300 (37,7%) на реальных файлах; 0/22 найденных Python syntax errors; 13/23 собственных «good» примеров дают диагностику |
| Основные причины | нет парсера и проверки синтаксиса; построчные эвристики вместо token stream; конфиг не проброшен в правила; `extends` игнорируется; другие defaults; байты вместо символов; урезанный CLI/exit codes/кодировки |
| Рекомендация | Не «латать» AvnerCohen. Строить `yamllint-ng` вокруг эталонного oracle (Python yamllint 1.38.0). Принято: MIT-форк `hiromaily/yaml-lint-rs` (992/992 официально; независимая выборка — 289/300, но есть паники) |
| Целевой критерий | 100% совпадение кортежа `(file, line, column, level, rule, message)` на 992 upstream-фикстурах, плюс 100% совпадение config/CLI/exit-code поведения |

**Главный вывод:** `yamllint-rs` отстаёт не «на несколько версий», а архитектурно: это другой линтер с похожими названиями правил. Догоняющая правка по правилам не даст совместимости, пока не будет заменён frontend (токены/парсер/позиции) и модель конфигурации.

---

## 2. Методика

Что сделано:

1. Склонированы и изучены:
   - `adrienverge/yamllint` v1.38.0 (эталон);
   - `AvnerCohen/yamllint-rs` 0.1.4;
   - `hiromaily/yaml-lint-rs` 0.4.0 (референс полной совместимости на Rust, MIT).
2. Собран `yamllint-rs` 0.1.4 (`cargo build --release`, Rust 1.100.0).
3. Эталон запускался как `python3 -m yamllint` из исходников v1.38.0 с PyYAML 6.0.3 и pathspec 1.1.1.
4. Сравнивались диагностики в формате `parsable`: `file:line:column: [level] message (rule)`.
5. Корпуса:
   - 132 файла `tests/yaml-1.2-spec-examples` из upstream — стресс-тест синтаксиса и позиций;
   - 300 случайных реальных YAML из `/config/legacy/home/projects` (Ansible, GitHub Actions, конфиги приложений) — проверка на практических данных;
   - 23 пары `sample-rules/*/good.yaml|bad.yaml` из самого `yamllint-rs`.
6. Точечные repro-кейсы: конфиг, `extends`, кодировки, CRLF, stdin, форматы, exit code, директивы, syntax error.

Ограничения:

- Для AvnerCohen полный replay 992 upstream-фикстур не выполнялся; цифры ниже — независимая выборочная проверка. Для `hiromaily/yaml-lint-rs` официальный аудит выполнен отдельно: 992/992 (см. `BASELINE-AUDIT.md`).
- Сообщения сравнивались там, где это важно; основная метрика — набор `(line, column, rule)`.
- Производительность не замерялась системно; заявления upstream/README о 20–60× не проверялись.

---

## 3. Факты о проектах

### 3.1. `adrienverge/yamllint` (Python)

| Параметр | Значение |
|---|---|
| Версия | 1.38.0, релиз 2026-01-13 |
| Лицензия | GPL-3.0 |
| Популярность | 3500★, 348 форков, 190 открытых issues |
| Код | 7 модулей ядра ≈ 1025 строк; 23 правила ≈ 3820 строк |
| Тесты | ≈ 11 тыс. строк (`tests` 3566 + `tests/rules` 7519) |
| Правила | 23: anchors, braces, brackets, colons, commas, comments, comments-indentation, document-end, document-start, empty-lines, empty-values, float-values, hyphens, indentation, key-duplicates, key-ordering, line-length, new-line-at-end-of-file, new-lines, octal-values, quoted-strings, trailing-spaces, truthy |
| Модель правил | token / comment / line; токены PyYAML `BaseLoader` |
| Конфиг | `extends` (default/relaxed/файл), `ignore`, `ignore-from-file`, `yaml-files`, `locale`, per-rule `ignore`, `level`, валидация типов и неизвестных опций |
| Поиск конфига | `.yamllint`, `.yamllint.yaml`, `.yamllint.yml` вверх до home/root; `YAMLLINT_CONFIG_FILE`; `$XDG_CONFIG_HOME/yamllint/config` |
| CLI | файлы/каталоги, stdin (`-`), `-c`, `-d`, `--list-files`, `-f parsable|standard|colored|github|auto`, `-s/--strict`, `--no-warnings`, `-v/--version` |
| Кодировки | автоопределение UTF-8/UTF-16/UTF-32, BOM (с 1.37.0) |
| Exit codes | 0 — чисто; 1 — есть error; 2 — только warnings в strict; warnings без strict → 0 |
| Ключевые свежие изменения | 1.37.0 авто-кодировки; 1.36.0 `key-ordering.ignored-keys`, `quoted-strings.check-keys`; 1.38.0 `quoted-strings.quote-type: consistent`, gitignore-семантика |

### 3.2. `AvnerCohen/yamllint-rs` (Rust)

| Параметр | Значение |
|---|---|
| Версия | 0.1.4 (crates.io: 0.1.1) |
| История | создан 2025-11-05, последний push 2025-11-07; CHANGELOG содержит противоречивые даты (`0.1.4 — 2025-01-XX`) |
| Лицензия | в `Cargo.toml` MIT, файла LICENSE в репозитории нет; GitHub license = null |
| Популярность | 5★, 2 форка, 2 открытых issues/PR |
| Код | ≈ 11,8 тыс. строк Rust |
| Зависимости | `yaml-rust 0.4` (не поддерживается), `serde_yaml 0.9` (deprecated), `regex`, `rayon`, `ignore`, `clap` |
| Правила | 23 названия, но конфиг применяется только к `line-length`, `indentation`, `trailing-spaces` |
| Модель | `yaml_rust::scanner` + построчные эвристики; отдельного парсера и syntax-проверки нет |
| CLI | файлы/каталоги, `-c`, `--fix`, `-f standard|colored|auto`, `-v` (verbose), `--no-progress`; нет stdin, `-d`, `--list-files`, `--strict`, `--no-warnings`, parsable/github |
| Exit code | 1 при любой диагностике, включая warnings |
| Кодировки | только UTF-8 (`read_to_string`), UTF-16 падает с ошибкой |
| Тесты | собственные unit/integration; upstream-фикстуры не replay-ятся |

### 3.3. `hiromaily/yaml-lint-rs` — важный ориентир

| Параметр | Значение |
|---|---|
| Версия | 0.4.0, активен (push 2026-11-28) |
| Лицензия | MIT |
| Код | ≈ 14,3 тыс. строк Rust, включая локальный patched `yaml-rust2 0.13.2` |
| Заявленная совместимость | аудит всех 23 rule-модулей и syntax-тестов yamllint v1.38.0: **992/992** совпадений по location/severity/message |
| Независимая проверка | на 132 YAML spec examples — 95/132 (72,0%) exact; на 300 реальных файлах — **289/300 (96,3%)** exact |
| Найденный дефект | **43/2410 файлов паникуют** (`directives.rs:96`, index out of bounds) |
| Что доказывает | полная совместимость yamllint на Rust достижима; ключ — patched scanner/parser с точными marks и replay upstream-фикстур. Но даже лучший Rust-прототип не production-ready: нужен hardening от паник |

Это не призыв копировать код, а доказательство выполнимости и ориентир по архитектуре и трудозатратам. Форк требует независимого аудита, исправления паник и собственного CI.

---

## 4. Количественные результаты

### 4.1. YAML 1.2 spec examples (132 файла, дефолтный конфиг)

| Метрика | Результат |
|---|---:|
| Точное совпадение всего набора диагностик | **22 / 132 (16,7%)** |
| Jaccard по `(line, column, rule)` | **0,248** (145 / 584) |
| Диагностик Python | 330 |
| Диагностик Rust | 399 |
| Python нашёл syntax error | 22 файла |
| Rust нашёл syntax error | **0** |
| Файлов, где Python чист, а Rust выдал диагностику | 12 |
| `indentation`: Python / Rust | 23 / **108** |
| `truthy`: Python / Rust | 3 / **12** |
| `colons`: Python / Rust | 48 / 33 |
| `brackets`: Python / Rust | 43 / 22 |

Вывод: Rust массово переоткрывает indentation и truthy, теряет colons/brackets/commas и полностью не видит syntax errors.

### 4.2. Реальные файлы (300 случайных YAML из рабочих проектов)

| Метрика | Результат |
|---|---:|
| Точное совпадение набора диагностик | **113 / 300 (37,7%)** |
| Оба чистые | 10 |
| Python чист, Rust выдал диагностику | 6 |
| Лишние диагностики Rust | `indentation` 1114, `truthy` 836, `line-length` 63, `comments` 42, `braces` 22, `document-start` 21, `hyphens` 13 |
| Пропущенные Rust | `braces` 22, `document-start` 15, `comments-indentation` 15, `truthy` 7, `colons` 5, `indentation` 4, `empty-lines` 2, `key-duplicates` 1, `syntax` 1 |

Даже там, где наборы частично пересекаются, Rust добавляет в разы больше шума. Для CI это означает постоянные false positive и отключение линтера.

### 4.3. Сравнение с `hiromaily/yaml-lint-rs` 0.4.0

Тот же корпус, тот же oracle:

| Метрика | AvnerCohen 0.1.4 | hiromaily 0.4.0 |
|---|---:|---:|
| YAML spec examples, exact | 22 / 132 (16,7%) | **95 / 132 (72,0%)** |
| Реальные файлы, exact | 113 / 300 (37,7%) | **289 / 300 (96,3%)** |
| Python-clean → Rust diagnostic | 6 файлов | **0 файлов** |
| Лишние диагностики на реальных файлах | indentation 1114, truthy 836, line-length 63 и др. | indentation 3, trailing-spaces 1 |
| Паники | не обнаружены в выборочных запусках | **43 / 2410** (`directives.rs:96`, index out of bounds) |
| Пропуски на реальных файлах | braces, document-start, comments-indentation, syntax и др. | line-length (из-за паник), document-start, colons |

Вывод: `hiromaily` доказывает достижимость почти полной совместимости и является лучшей базой для форка, но **не может быть принят без hardening**: 3,3% файлов вызывают panic, а значит CI-надёжность не обеспечена.

### 4.4. Собственные примеры `yamllint-rs`

С дефолтным конфигом **13 из 23** файлов `sample-rules/*/good.yaml` дают диагностику. Python на тех же файлах с соответствующими `config.yaml` — **0 из 23**.

Примеры:

```text
sample-rules/indentation/good.yaml
  16:7  error  wrong indentation: expected 2 but found 6
  23:5  error  wrong indentation: expected 2 but found 4

sample-rules/anchors/good.yaml
   9:1  error  wrong indentation: expected 2 but found 0
```

Это подтверждает: проблема не только в конфиге, но и в алгоритмах. При попытке передать соответствующие `sample-rules/*/config.yaml` через `--config` Rust падает с `Error: missing field \`global\`` — то есть даже штатные примеры проекта не загружаются.

### 4.5. Точечные repro

#### (а) `truthy` ловит числа, ключи, строки и комментарии

```yaml
a: 1
```

Python: только `document-start`.  
Rust: дополнительно `1:4 warning truthy value should be one of [false, true]`.

`truthy.rs` содержит в списке `"1" | "0"` и сканирует `line.split_whitespace()`, то есть все слова строки, включая ключи, значения в кавычках и текст комментариев.

#### (б) `line-length` считает байты, а не символы

Файл:

```yaml
# prepare.yml выполняется внутри install-docker.yml до SSH-подключения
```

Python: 70 символов, ошибки нет.  
Rust: 100 байт → `line too long (100 > 80 characters)`.

#### (в) `colons` / `commas` на flow-коллекциях

```yaml
b:  [1,2]
```

Python:

```text
1:4 error too many spaces after colon (colons)
1:8 error too few spaces after comma (commas)
```

Rust:

```text
2:2 error too many spaces after colon (colons)
```

Неверная строка/колонка, потерян `commas`.

#### (г) `extends: relaxed` игнорируется

```yaml
# .yamllint
extends: relaxed
```

```yaml
foo: yes
```

Python: чисто.  
Rust: `document-start` + `truthy`.

#### (д) Простой `rules:`-конфиг вообще не загружается

```yaml
rules:
  truthy:
    allowed-values: ['true', 'false']
```

```text
Error: missing field `global`
```

Причина: `parse_original_yamllint_format` не распознаёт такой файл, а fallback идёт в `serde_yaml` на внутреннюю структуру `Config`, где `global` обязателен.

#### (е) Проброска настроек правил

```yaml
extends: default
rules:
  truthy:
    allowed-values: ['true', 'false']
```

`truthy` всё равно ругается на `1`, потому что `RuleFactory` создаёт `TruthyRule::new()` и не вызывает `set_config` (как и для 20 других правил).

#### (ж) Exit code

Файл только с warning:

```text
Python: rc=0 (без strict), rc=2 (со strict)
Rust:   rc=1
```

#### (з) Кодировки и переводы строк

| Кейс | Python | Rust |
|---|---|---|
| UTF-16 файл | OK | `Error: stream did not contain valid UTF-8` |
| CRLF | `1:4 error wrong new line character: expected \n` | `1:1 warning mixed line endings found: unix, dos` |
| Syntax error (`key: [unclosed`) | `2:1 error syntax error: expected ',' or ']'...` | syntax error отсутствует |
| stdin (`-`) | работает | пытается открыть файл `-` |
| `-f github` | работает | неизвестный формат/нет поддержки |
| `--list-files` | работает | отсутствует |

#### (и) Автопоиск конфига

Создан `.yamllint.yaml` — Python его находит, Rust ищет только `.yamllint` и не находит.  
Не поддерживаются `YAMLLINT_CONFIG_FILE` и `$XDG_CONFIG_HOME/yamllint/config`.

---

## 5. Корневые причины отставания

1. **Нет полноценного frontend.** Используется только `yaml_rust::scanner`; нет парсера, нет проверки синтаксиса, нет точной модели prev/next/nextnext, нет восстановления комментариев между токенами. Правила вынуждены угадывать структуру по строкам.
2. **Построчные эвристики вместо токенов.** `truthy`, `key-ordering`, `quoted-strings`, `new-lines`, `float-values` и др. работают с `content.lines()` и `split_whitespace()`. Отсюда ложные срабатывания на ключах, комментариях, вложенности и flow-коллекциях.
3. **Конфиг не связан с правилами.** Типы настроек есть, парсер частично заполняет `settings`, но `RuleFactory` применяет их только для `line-length`, `indentation`, `trailing-spaces`. Остальные 20 правил всегда работают на дефолтах.
4. **`extends` не реализован.** Наличие ключа лишь переключает ветку парсинга; слияния с `default`/`relaxed`/файлом нет.
5. **Другие defaults.**
   - `indentation.spaces`: Python `consistent`, Rust `2`.
   - `quoted-strings.required`: Python `true`, Rust `only-when-needed`.
   - `new-lines` severity: Python `error`, Rust `warning`.
   - `truthy` сканирует `1/0`, Python — только YAML 1.1/1.2 truthy-слова.
6. **Байты вместо Unicode-символов.** `line.len()`, `line[start..]`; ошибки на кириллице и потенциальный panic на не-ASCII boundary.
7. **Урезанный CLI/IO.** Нет stdin, config-data, list-files, strict, no-warnings, parsable/github; exit code не различает warning/error; нет авто-декодирования.
8. **Нет oracle-тестов.** Собственные тесты проверяют ожидания самого проекта, а не поведение upstream. Нет replay 992 фикстур, нет дифференциального фаззинга.
9. **Заброшенность и зависимости.** Два дня разработки, 13 месяцев без push; `yaml-rust 0.4` и `serde_yaml 0.9` не развиваются.

---

## 6. Матрица совместимости правил

Обозначения: ✅ — поведение близко/подтверждено; ⚠️ — частично, есть расхождения; ❌ — несовместимо или не работает; «не проброшен» — настройки парсятся, но не применяются.

| Правило | Опции Python (default) | Состояние в yamllint-rs | Статус |
|---|---|---|---|
| anchors | `forbid-undeclared-aliases=true`, `forbid-duplicated-anchors=false`, `forbid-unused-anchors=false` | свои флаги; default совпадает; в конфиге изобретён `max-length`; не проброшен | ⚠️ |
| braces | `forbid=false|non-empty`, `min/max-spaces-inside=0`, `min/max-spaces-inside-empty=-1` | структура есть, не проброшена; `forbid` свой enum | ❌ |
| brackets | то же, `forbid` допускает `non-empty` | `forbid: bool`, `non-empty` не поддержан; не проброшен | ❌ |
| colons | `max-spaces-before=0`, `max-spaces-after=1` | не проброшен; ошибки строк/колонок на flow | ❌ |
| commas | `max-spaces-before=0`, `min-spaces-after=1`, `max-spaces-after=1` | не проброшен; не находит `[1,2]` | ❌ |
| comments | `require-starting-space=true`, `ignore-shebangs=true`, `min-spaces-from-content=2` | только `min-spaces`; два других отсутствуют; не проброшен | ❌ |
| comments-indentation | без опций | своя эвристика `indent=2`, расходится на вложенности | ⚠️ |
| document-end | `present=true` (правило выключено) | не проброшен | ⚠️ |
| document-start | `present=true` | не проброшен | ⚠️ |
| empty-lines | `max=2`, `max-start=0`, `max-end=0` | парсится, не проброшен; своя логика | ⚠️ |
| empty-values | `forbid-in-block-mappings=true`, `forbid-in-flow-mappings=true`, `forbid-in-block-sequences=true` | один `forbid_empty`; нет трёх режимов; не проброшен | ❌ |
| float-values | `require-numeral-before-decimal=false`, `forbid-scientific-notation=false`, `forbid-nan=false`, `forbid-inf=false` | только `nan/inf`, причём default `true` вместо `false`; не проброшен | ❌ |
| hyphens | `max-spaces-after=1` | не проброшен; лишние срабатывания | ❌ |
| indentation | `spaces=consistent|int`, `indent-sequences=true|false|whatever|consistent`, `check-multi-line-strings=false` | `spaces: usize`, `indent_sequences: bool`; `consistent/whatever` невозможны; default 2 вместо consistent | ❌ |
| key-duplicates | `forbid-duplicated-merge-keys=false` | не проброшен; своя реализация | ⚠️ |
| key-ordering | `ignored-keys=[]` (с 1.36) | опция `order` (устаревшая), `require_alphabetical`; `ignored-keys` нет; построчно, без вложенности | ❌ |
| line-length | `max=80`, `allow-non-breakable-words=true`, `allow-non-breakable-inline-mappings=false` | проброшен, но считает байты; эвристика non-breakable отличается | ⚠️ |
| new-line-at-end-of-file | без опций | в целом есть | ✅ |
| new-lines | `type=unix|dos|platform` | тип не проброшен; severity warning вместо error; сообщение/позиция другие | ❌ |
| octal-values | `forbid-implicit-octal=true`, `forbid-explicit-octal=true` | флаги есть, не проброшены | ❌ |
| quoted-strings | `quote-type=any|single|double|consistent`, `required=true|false|only-when-needed`, `extra-required`, `extra-allowed`, `allow-quoted-quotes`, `check-keys` | только `required` и `quote_type`; default `only-when-needed` вместо `true`; 4 опции отсутствуют; построчно | ❌ |
| trailing-spaces | без опций | работает; добавлена несуществующая `allow` | ✅ |
| truthy | `allowed-values=['true','false']`, `check-keys=true`; учёт `%YAML 1.1/1.2` | ловит `1/0`, ключи, строки, комментарии; `check-keys` и `%YAML` не поддержаны; не проброшен | ❌ |

Итого: безоговорочно близки только 2 правила (`new-line-at-end-of-file`, `trailing-spaces`); частично — 6; несовместимы — 15.

---

## 7. Матрица конфигурации и CLI

| Возможность | Python 1.38 | yamllint-rs | Статус |
|---|---|---|---|
| Поиск `.yamllint` | да | да | ✅ |
| Поиск `.yamllint.yaml` / `.yamllint.yml` | да | нет | ❌ |
| Остановка поиска на home/root | да | нет (идёт до root) | ❌ |
| `YAMLLINT_CONFIG_FILE` | да | нет | ❌ |
| `$XDG_CONFIG_HOME/yamllint/config` | да | нет | ❌ |
| `extends: default/relaxed/файл` | да | игнорируется | ❌ |
| `-d/--config-data` и shorthand | да | нет | ❌ |
| Валидация неизвестных опций/типов | да, точные сообщения | почти нет | ❌ |
| `ignore` / `ignore-from-file` (gitignore) | полноценно | упрощённое; только первый файл; неверная база | ⚠️ |
| `yaml-files` | да | игнорируется (только `*.yaml/*.yml`) | ❌ |
| per-rule `ignore` | gitignore-семантика | `file_path.contains(pattern)` | ❌ |
| per-rule `level` | error/warning | error/warning/info | ⚠️ |
| `locale` / locale-aware key-ordering | да | нет | ❌ |
| stdin `-` | да | нет | ❌ |
| `--list-files` | да | нет | ❌ |
| `-f parsable/standard/colored/github/auto` | все | standard/colored/auto | ❌ |
| `-s/--strict` | да | нет | ❌ |
| `--no-warnings` | да | нет | ❌ |
| Exit 0/1/2 | да | только 0/1 | ❌ |
| UTF-8/16/32 + BOM | да | только UTF-8 | ❌ |
| CRLF-позиции и сообщения | да | расходятся | ❌ |
| Syntax error | да | нет | ❌ |
| `%YAML 1.1/1.2` | да (truthy) | нет | ❌ |
| Директивы `disable/enable/disable-line/disable-file` | да | частично; inline `disable` трактуется как line-only; текст комментариев сканируется правилами | ⚠️ |
| Параллельная обработка | нет | да | ➕ (расширение) |
| `--fix` | нет | да | ➕ (расширение, но несовместимо по поведению) |

---

## 8. Что считать «максимальным соответствием»

Контракт `yamllint-ng` 1.0:

1. **Oracle = yamllint 1.38.0.** Любое поведенческое решение сверяется с ним, а не с README/старой версией.
2. **Диагностика.** Для одного и того же файла + конфига + флагов наборы проблем совпадают по `(line, column, level, rule, message)` и порядку вывода.
3. **Конфиг.** Семантика `extends`, валидации, ignore, yaml-files, locale и per-rule настроек совпадает; ошибки конфига — с тем же текстом и ненулевым кодом.
4. **CLI/IO.** Все флаги, stdin, форматы вывода, exit codes, авто-кодировки и обработка CRLF совпадают.
5. **Правила.** Все 23 правила и все их опции реализованы; defaults 1:1.
6. **Устойчивость.** Нет паник на произвольных байтах; нет ложных срабатываний на py-clean корпусе.
7. **Производительность.** Не хуже Python и, желательно, ≥10× на типовых файлах; параллелизм не меняет порядок вывода.
8. **Совместимость по версиям.** Каждый релиз upstream проходит replay; расхождения либо исправляются, либо попадают в публичный `DIVERGENCES.md` с обоснованием.

Не входит в 1.0:

- собственные правила, не существующие в upstream;
- autofix как обязательная функция (можно оставить экспериментальным флагом, выключенным по умолчанию);
- JSON-вывод, LSP, editor-плагины;
- замена Python-API.

---

## 9. Варианты реализации

| Вариант | Суть | Плюсы | Минусы | Оценка |
|---|---|---|---|---|
| A. Инкрементально чинить AvnerCohen | Заменить scanner, переписать правила, починить конфиг | знакомый код | фактически переписать 70–80%; построчные правила и тесты придётся выбросить; риск унаследовать архитектурные ошибки | 14–18 чел.-недель, высокий риск |
| B. Форк `hiromaily/yaml-lint-rs` (MIT) | Взять проверенный frontend/правила, добавить CLI/кодировки/CI, переименовать | уже заявлен 992/992; MIT; активен; экономия 8–12 недель | маленький проект (8★); 43/2410 паник на полном корпусе; локальный patched `yaml-rust2`; нужен собственный аудит и сопровождение | 4–8 чел.-недель до продукта + hardening |
| C. Clean-room | Новая кодовая база, поведение — из документации и oracle-тестов, код — независимый | чистая лицензия, полный контроль | дольше и дороже; high risk на тонких местах (indentation, quoted-strings, directives) | 16–22 чел.-недели |

**Принято 2026-12-11:** вариант **B с элементами C**:

- берём MIT-код `yaml-lint-rs` как bootstrap (scanner/parser, 23 правила, audit harness);
- **сразу устраняем паники** (`directives.rs:96`, 43/2410 реальных файлов) и закрываем их fuzz-тестами;
- переписываем CLI/конфиг/IO/директивы под точный контракт 1.38.0;
- обязательно проводим независимый replay 992 фикстур и реальный корпус;
- сохраняем возможность clean-room замены компонентов;
- лицензия итогового продукта — MIT/Apache-2.0; upstream-фикстуры и GPL-код Python не включаем в поставку, для тестов используем отдельный GPL-совместимый harness или генерируем фикстуры из поведения.

Подробный разбор базы и ошибок — в [`BASELINE-AUDIT.md`](BASELINE-AUDIT.md). Если юридические требования исключают даже тестовое использование GPL-фикстур — clean-room, но с тем же oracle-подходом и бюджетом +50%.

---

## 10. Дорожная карта (сводка)

| Этап | Содержание | Выход | Оценка |
|---|---|---|---|
| 0. Baseline | Заморозить 1.38.0, собрать oracle-harness, 992 фикстуры, реальный корпус, метрики | CI, который показывает diff по каждой фикстуре | 1 нед. |
| 1. Frontend | Декодирование UTF-8/16/32, scanner/parser, marks, комментарии, syntax errors, multi-doc, `%YAML` | token/line/comment stream с точными позициями | 3–4 нед. |
| 2. Config | Модель, `extends`, валидация, discovery, env/XDG, ignore, yaml-files, locale, per-rule | 100% config-тестов upstream | 2 нед. |
| 3. Rule engine | token/comment/line, directives, severity, порядок, defaults, 23 правила | 100% rule-фикстур | 6–8 нед. |
| 4. CLI/IO | stdin, config-data, list-files, strict, no-warnings, форматы, exit codes, кодировки | 100% CLI-тестов | 2 нед. |
| 5. Hardening | Replay 992, дифференциальный фаззинг, реальные репозитории, бенчмарки, упаковка | v1.0 | 3–4 нед. |
| **Итого** | | | **17–21 чел.-нед.** (1 инженер), **9–11 недель** (2 инженера) |

Оценка выше — для clean-room или полной переработки frontend. При выборе варианта B (форк `yaml-lint-rs`) срок до продукта — 4–8 недель, но с обязательным исправлением паник и независимым replay 992 фикстур.

Детальный план, требования и задачи — в `openspec/changes/establish-yamllint-ng/`.

---

## 11. Риски

| Риск | Вероятность | Влияние | Митигация |
|---|---|---|---|
| Тонкие расхождения PyYAML vs yaml-rust2 на экзотическом YAML | высокая | высокое | vendored patched scanner, replay 992, дифференциальный фаззинг, fallback на libyaml |
| Паники в форке `yaml-lint-rs` (43/2410 реальных файлов) | подтверждена | высокое | воспроизвести, исправить выходы за границы, fuzz + `panic=abort` в release, corpus gate |
| GPL-заражение при копировании кода/тестов Python | средняя | высокое | clean-room для кода; GPL-тесты только в отдельном harness; юридическая проверка |
| Сложность `indentation`, `quoted-strings`, `key-ordering` | высокая | среднее | port 1:1 из Python-алгоритма, отдельные golden-тесты, budget на 2–3 итерации |
| Дрейф upstream | постоянная | среднее | pinned submodule + CI job «новая версия yamllint»; политика обновления |
| Производительность/память на больших файлах | средняя | среднее | streaming line model, rayon по файлам, benchmark gate |
| Кросс-платформенные отличия (CRLF, пути, locale) | средняя | среднее | CI matrix Linux/macOS/Windows; тесты с CRLF и не-ASCII путями |
| Маленькая команда/автобусный фактор | высокая | высокое | документация, ADR, тесты как спецификация, CI |

---

## 12. Источники и воспроизведение

Репозитории:

- https://github.com/adrienverge/yamllint (v1.38.0)
- https://github.com/AvnerCohen/yamllint-rs (0.1.4)
- https://github.com/hiromaily/yaml-lint-rs (0.4.0, `docs/yamllint-compatibility.md`)

Команды воспроизведения:

```bash
# Python oracle
git clone --branch v1.38.0 https://github.com/adrienverge/yamllint.git
python3 -m yamllint -f parsable file.yaml

# Rust
cargo build --release
./target/release/yamllint-rs file.yaml

# Сравнение корпусов
python3 audit.py            # 132 YAML spec examples
python3 audit_real2.py      # 300 реальных файлов
```

Ключевые файлы upstream:

- `yamllint/linter.py` — модель problem/directives/ordering;
- `yamllint/parser.py` — token/comment/line generator;
- `yamllint/config.py` — extends/validation/ignore;
- `yamllint/cli.py` — флаги, форматы, exit codes;
- `yamllint/rules/*.py` — 23 эталонных правила с `CONF`/`DEFAULT`;
- `yamllint/conf/default.yaml`, `relaxed.yaml`.
