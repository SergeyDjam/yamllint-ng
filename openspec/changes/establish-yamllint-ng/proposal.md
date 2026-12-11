# Proposal: establish yamllint-ng

## Why

Python `yamllint` — де-факто стандарт проверки YAML: 3500★, 23 правила, полный CLI, конфигурация с `extends`, gitignore-семантика, автоопределение кодировок и предсказуемые exit codes. Но он требует Python-рантайма, медленно стартует и неудобен для дистрибуции в CI и контейнерах.

Существующий `AvnerCohen/yamllint-rs` (0.1.4) позиционируется как замена, но по факту является прототипом:

- конфигурация применяется только к 3 из 23 правил;
- `extends` игнорируется;
- нет проверки синтаксиса YAML;
- позиции и поведение правил расходятся: на 132 YAML 1.2 spec examples точное совпадение только 22 (16,7%), Jaccard 0,248; на 300 реальных файлах — 113 (37,7%);
- `line-length` считает байты вместо Unicode-символов;
- `truthy` ловит числа, ключи и текст комментариев;
- нет stdin, `--strict`, `--no-warnings`, `--list-files`, форматов `parsable`/`github`, авто-декодирования UTF-16/32;
- warning-only файлы дают exit code 1 вместо 0/2.

Проект создан 2025-11-05, последний push — 2025-11-07, то есть 13 месяцев без развития. Догоняющие правки потребуют замены frontend, конфигурационной модели и большинства правил.

Нужен продукт `yamllint-ng`, который можно ставить как один бинарник и который ведёт себя как Python yamllint 1.38.0, а не «примерно похоже».

## What Changes

Создаётся новый Rust-проект `yamllint-ng` со следующими возможностями:

1. **Oracle-first совместимость.** Эталон — `adrienverge/yamllint` v1.38.0. Диагностика, конфиг, CLI и exit codes сверяются с ним автоматически.
2. **Полный YAML-frontend.** Декодирование UTF-8/16/32, BOM, token stream с точными marks, комментарии, строки, multi-document, `%YAML 1.1/1.2`, синтаксические ошибки как отдельная диагностика.
3. **Все 23 правила и все их опции.** Точные defaults, сообщения, колонки, severity и порядок вывода.
4. **Полная конфигурация.** `.yamllint`/`.yamllint.yaml`/`.yamllint.yml`, поиск до home/root, `YAMLLINT_CONFIG_FILE`, XDG, `extends`, `-c`, `-d`, `ignore`, `ignore-from-file`, `yaml-files`, `locale`, per-rule `ignore`/`level`.
5. **Полный CLI.** stdin, `--list-files`, `-s/--strict`, `--no-warnings`, форматы `parsable`/`standard`/`colored`/`github`/`auto`, корректные exit codes 0/1/2.
6. **Директивы.** `disable`, `enable`, `disable-line`, `disable-file` с точной областью действия.
7. **Качество.** 100% replay 992 upstream-фикстур, дифференциальный фаззинг, реальный корпус, отсутствие паник, бенчмарки, CI на Linux/macOS/Windows.
8. **Опциональное расширение.** `--fix` может остаться экспериментальным и выключенным по умолчанию; он не должен влиять на совместимость.

## Scope

Входит в scope:

- поведенческая совместимость с yamllint 1.38.0 на уровне диагностик, конфига, CLI и exit codes;
- один бинарник и библиотечный API для встраивания;
- тестовая инфраструктура с Python-oracle;
- упаковка: cargo-dist, Docker, man page, checksums, SBOM;
- документация: README, compatibility matrix, DIVERGENCES.md, migration guide.

Не входит в scope 1.0:

- новые правила, которых нет в upstream;
- LSP, editor-плагины, JSON-схема вывода;
- замена Python API;
- обязательный autofix;
- поддержка Python 3.9 и старее;
- гарантия совместимости с будущими версиями yamllint без обновления фикстур.

## Approach

**Решение 2026-12-11: форк `hiromaily/yaml-lint-rs` 0.4.0 (MIT, commit `b31d4c3`).**

Почему:

- официальный аудит базы: **992/992** фикстуры yamllint 1.38.0 в окружении с `en_US.UTF-8` (в нашем контейнере без locale — 988/988 сравнённых, 4 key-ordering fixture skipped);
- все 23 правила и большинство опций уже реализованы;
- есть собственный patched `yaml-rust2` scanner/parser с syntax diagnostics;
- MIT-лицензия совместима с продуктом;
- активный upstream (последний push 2026-11-28).

Что не так с базой (подробно — в `BASELINE-AUDIT.md`):

- **43 из 2410** реальных YAML-файлов паникуют (`core/src/rules/directives.rs:96`, выход за границы на не-ASCII);
- поддерживается только `disable-line rule:<one>`; нет `disable`, `enable`, `disable-file`, нескольких правил и all-rules;
- нет stdin, `-v`, `-s`, `--no-warnings`, `-f github`, `-f auto`;
- `-d` означает preset, а не config-data; `-c`/`-d` не взаимоисключающи;
- нет UTF-8 BOM/UTF-16/32 для YAML-входа;
- конфиг молча принимает unknown rule/option/type и невалидный корень;
- нет env/XDG-конфига и остановки поиска на `$HOME`;
- другие ANSI-коды и лишний summary в stderr;
- symlink-каталоги обходятся, в отличие от Python.

План:

1. Заморозить oracle: upstream v1.38.0 как submodule и Python-окружение в CI.
2. Форкнуть базу, сохранить commit и добавить `BASELINE-AUDIT.md` как исходную точку.
3. **Сначала P0-1**: убрать паники, покрыть 43 файла и fuzz.
4. Затем директивы, encoding/IO, config validation/discovery, CLI/вывод, symlink, syntax edge cases.
5. Сохранить 992/992 как регрессионный gate на каждом шаге.
6. Расширения (`--fix`, JSON, `--jobs`, `--color`) оставить opt-in и не менять default-поведение.
7. Зафиксировать divergence policy: любое отличие — только осознанное и задокументированное.

Альтернативы отклонены:

- **Инкрементально чинить AvnerCohen/yamllint-rs** — 14–18 чел.-недель, высокий риск унаследовать архитектуру; фактическая совместимость 16,7%/37,7%.
- **Clean-room с нуля** — 16–22 чел.-недели, чистая лицензия, максимальный контроль; остаётся fallback, если юридические ограничения запрещают GPL-фикстуры даже в тестах.
- **Использовать `yaml-lint-rs` как есть** — нельзя: паники и неполный CLI/config/directives/encoding.

## Success Metrics

| Метрика | Цель |
|---|---:|
| Upstream rule-фикстуры (v1.38.0) | 992/992 exact, без регрессий после каждого изменения |
| Config-тесты upstream | 100% |
| CLI-тесты upstream | 100% |
| Директивы | 100% форм Python (`disable`, `enable`, `disable-line`, `disable-file`) |
| Python-clean реальный корпус | 0 false positive |
| Panics на 2410 реальных файлах | 43 → **0** |
| Panics на фаззинге | 0 |
| Покрытие правил/опций | 23/23 правил, 100% опций |
| Производительность | не медленнее Python, ≥10× на типовом файле |
| Платформы | Linux x86_64/aarch64, macOS x86_64/aarch64, Windows x86_64 |
| Время до v1.0 | 4–8 недель после форка при 2 инженерах (fork + hardening) |

## Impact

- Форк `hiromaily/yaml-lint-rs` 0.4.0 переименовывается в `yamllint-ng`; Python-код не входит в поставку.
- Сохраняется MIT-лицензия и авторство upstream; добавляется NOTICE и список изменений.
- CI получает детерминированный линтер с совместимым поведением и быстрым стартом.
- Пользователи могут заменить `yamllint` на `yamllint-ng` без изменения конфигов и ожиданий по exit code.
- Появляется публичный контракт совместимости и процесс обновления при выходе новых версий upstream.
- Лицензия продукта: MIT/Apache-2.0; GPL-код и upstream-фикстуры не включаются в артефакты поставки.

## Risks

| Риск | Митигация |
|---|---|
| Паники в базе (43/2410 файлов) | P0-1: безопасное отображение char→byte, 43 regression-файла, fuzz, corpus gate |
| Расхождения PyYAML и Rust-scanner на экзотическом YAML | replay 992, дифференциальный фаззинг, fallback на libyaml, vendored patches |
| GPL-заражение | код базы MIT; GPL-тесты только в отдельном harness, юридическая проверка |
| Сложные правила (`indentation`, `quoted-strings`, `key-ordering`) | уже проходят 992/992; не ломать при добавлении CLI/config/directives |
| Дрейф upstream | pinned commit + регулярный merge; CI job на новую версию upstream; DIVERGENCES.md |
| Маленькая команда/автобусный фактор | тесты как спецификация, ADR, документация, CI |
