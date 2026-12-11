# Tasks

## 1. Baseline adoption

- [ ] 1.1 Форкнуть `hiromaily/yaml-lint-rs` на commit `b31d4c3` (0.4.0) в репозиторий `yamllint-ng`; проверить: `git log -1` и `cargo build --release`.
- [ ] 1.2 Сохранить MIT-лицензию, добавить `NOTICE` с авторством upstream и `UPSTREAM.md` с commit/датой; проверить: юридический чек-лист.
- [ ] 1.3 Переименовать продукт и бинарник в `yamllint-ng`; проверить: `yamllint-ng --version` и отсутствие старого имени в help.
- [ ] 1.4 Зафиксировать oracle: git submodule `adrienverge/yamllint` на теге `v1.38.0`; проверить: `git submodule status` и `python -m yamllint --version`.
- [ ] 1.5 Добавить `xtask oracle-env` для изолированного Python-окружения (PyYAML/pathspec); проверить: работает на чистой машине.
- [ ] 1.6 Прогнать официальный `tests/audit_yamllint.py`; проверить: 992/992, результат приложен к репозиторию.
- [ ] 1.7 Воспроизвести `BASELINE-AUDIT.md`: 132 spec examples, 300 реальных файлов, 2410 файлов на паники; проверить: цифры совпадают.
- [ ] 1.8 Собрать корпус `tests/corpus/panics/` из 43 падающих файлов; проверить: каждый воспроизводит panic на базе.
- [ ] 1.9 Добавить `tests/corpus/clean/` с py-clean реальными файлами; проверить: Python не выдаёт диагностик.
- [ ] 1.10 Оформить ADR-0 (форк), ADR-1 (oracle), ADR-2 (frontend); проверить: ревью и ссылки в `design.md`.
- [ ] 1.11 Установить `en_US.UTF-8` в CI и локальном oracle-окружении; проверить: `locale -a` и 992/992, а не 988/988.

## 2. P0-1: паники на не-ASCII

- [x] 2.1 Локализовать `core/src/rules/directives.rs:96` и воспроизвести минимальный кейс с кириллицей/эмодзи и комментарием; проверить: unit-тест падает на базе.
- [x] 2.2 Заменить прямую индексацию `offsets[index]` на безопасное отображение `char index → byte offset` с проверкой границ; проверить: unit-тесты на границы и не-ASCII.
- [ ] 2.3 Проверить `non_comment_ranges()` на `\r\n`, BOM, табах, quoted/block scalars; проверить: таблица тестов.
- [ ] 2.4 Прогнать 43 panic-файла; проверить: 0 паник, диагностики совпадают с Python.
- [ ] 2.5 Добавить fuzz-target на `directives::collect`/`comments`; проверить: 1 час без crash.
- [ ] 2.6 Добавить release-gate «нет `panicked at`» на полном корпусе 2410 файлов; проверить: CI job.
- [x] 2.7 Проверить, что исправление не изменило 992/992; проверить: официальный аудит.
- [ ] 2.8 Задокументировать причину и фикс в `docs/divergences.md`/CHANGELOG; проверить: ревью.

## 3. Директивы

- [ ] 3.1 Переписать `collect()`: поддержать `# yamllint disable` (все правила) и `disable rule:a rule:b`; проверить: unit-тесты.
- [ ] 3.2 Поддержать `# yamllint enable` и `enable rule:...`; проверить: сценарии block/inline.
- [ ] 3.3 Поддержать `disable-line` без rule, с одним и несколькими rule; проверить: upstream directive-тесты.
- [ ] 3.4 Поддержать `# yamllint disable-file` в первой строке; проверить: файл полностью пропускается.
- [ ] 3.5 Реализовать точную область действия inline/block для `disable`/`enable`; проверить: diff с Python.
- [ ] 3.6 Не считать `#` внутри quoted/block scalars директивой; проверить: тесты из `directives.rs`.
- [ ] 3.7 Не сканировать текст комментариев правилами (`truthy`, `comments`); проверить: регрессионный тест.
- [ ] 3.8 Прогнать upstream `test_linter.py`/directive-кейсы; проверить: 100%.
- [ ] 3.9 Добавить regression-тесты на все формы директив; проверить: покрытие.

## 4. Encoding/IO

- [ ] 4.1 Реализовать декодирование YAML-файлов UTF-8/16/32 + BOM (перенести логику `read_config_text` в общий модуль); проверить: таблица кодировок.
- [ ] 4.2 Исправить UTF-8 BOM: не выдавать syntax error; проверить: BOM-файл совпадает с Python.
- [ ] 4.3 Поддержать stdin `-` с авто-декодированием; проверить: UTF-8/16 stdin.
- [ ] 4.4 Проверить CRLF/LF/mixed, последнюю строку без `\n`, NUL/control chars; проверить: diff с Python.
- [ ] 4.5 Реализовать ошибку чтения для невалидной кодировки с кодом/текстом Python; проверить: exit 255.
- [ ] 4.6 Проверить, что `--fix` не портит BOM/CRLF/UTF-16; проверить: тесты.
- [ ] 4.7 Добавить fuzz-target на декодер; проверить: без panic.

## 5. Конфигурация

- [ ] 5.1 Сделать строгую валидацию корня: non-mapping → ошибка; проверить: `test_config.py`.
- [ ] 5.2 Сделать строгую валидацию `rules`: non-mapping → ошибка; проверить: upstream.
- [ ] 5.3 Сделать unknown rule → ошибка с текстом Python; проверить: upstream.
- [ ] 5.4 Сделать unknown option → ошибка для всех правил; проверить: upstream.
- [ ] 5.5 Сделать неверный тип/значение → ошибка с текстом Python; проверить: upstream.
- [ ] 5.6 Убрать лишние ограничения: `line-length.max: 0`, `indentation.spaces: 0/17`; проверить: принимаются как Python.
- [ ] 5.7 Привести порядок поиска к Python: `.yamllint` → `.yaml` → `.yml`; проверить: тест с обоими файлами.
- [ ] 5.8 Остановить поиск на `$HOME` и корне FS; проверить: тест.
- [ ] 5.9 Добавить `YAMLLINT_CONFIG_FILE`; проверить: env-тест.
- [ ] 5.10 Добавить XDG config; проверить: env-тест.
- [ ] 5.11 Реализовать `-d/--config-data` (YAML-строка и shorthand); проверить: CLI-тесты.
- [ ] 5.12 Сделать `-c`/`-d` взаимоисключающими; проверить: exit code Python.
- [ ] 5.13 Проверить `extends` default/relaxed/файл, циклы, относительные пути; проверить: upstream + новые тесты.
- [ ] 5.14 Проверить `ignore`/`ignore-from-file`/`yaml-files`/per-rule ignore на pathspec-семантике; проверить: differential.
- [ ] 5.15 Проверить `locale` на Linux/macOS/Windows; проверить: CI.
- [ ] 5.16 Привести тексты ошибок и exit code к Python; проверить: diff stderr.

## 6. CLI

- [ ] 6.1 Привести аргументы к Python: позиционные, `-`, `-c`, `-d`, `--list-files`, `-f`, `-s/--strict`, `--no-warnings`, `-v/--version`, `-h`.
- [ ] 6.2 Добавить `-v/--version`; проверить: вывод и код 0.
- [ ] 6.3 Добавить короткий `-s`; проверить: strict exit 2.
- [ ] 6.4 Добавить `--no-warnings`; проверить: скрывает warning, но max level как Python.
- [ ] 6.5 Добавить `-` stdin и взаимоисключение с файлами; проверить: CLI-тест.
- [ ] 6.6 Добавить `-f github`; проверить: group/annotation/endgroup.
- [ ] 6.7 Добавить `-f auto`; проверить: GitHub Actions/TTY/pipe.
- [ ] 6.8 Исправить exit codes: 0/1/2/255; проверить: таблица сценариев.
- [ ] 6.9 Исправить ошибки аргументов/файлов; проверить: diff Python.
- [ ] 6.10 Проверить `--list-files` с ignore/yaml-files; проверить: diff.
- [ ] 6.11 Оставить `--fix`/`--dry-run`/`-j`/`--color`/JSON как opt-in; проверить: default-поведение не меняется.

## 7. Вывод

- [ ] 7.1 `standard`: добавить пустую строку после файла, убрать summary в stderr по умолчанию; проверить: byte-diff.
- [ ] 7.2 `colored`: привести ANSI-коды к Python (underline filename, dim coordinates, yellow/red level, dim rule); проверить: byte-diff.
- [ ] 7.3 `parsable`: сохранить точное совпадение; проверить: byte-diff.
- [ ] 7.4 `github`: реализовать формат; проверить: upstream cli-тест.
- [ ] 7.5 `auto`: реализовать выбор формата; проверить: env/TTY.
- [ ] 7.6 Проверить порядок файлов/диагностик; проверить: повторные запуски и `-j`.
- [ ] 7.7 Убедиться, что JSON/`--fix` не попадают в stdout без явного флага.

## 8. File discovery

- [ ] 8.1 Заменить `follow_links(true)` на политику Python (не следовать symlink-каталогам); проверить: symlink-тест.
- [ ] 8.2 Обработать битые symlink как Python; проверить: тест.
- [ ] 8.3 Проверить explicit files с ignore; проверить: diff.
- [ ] 8.4 Проверить порядок обхода и дедупликацию; проверить: тест с двумя каталогами.
- [ ] 8.5 Проверить ошибки обхода/чтения; проверить: exit 255.
- [ ] 8.6 Проверить `.yamllint` как YAML-файл; проверить: `--list-files`.
- [ ] 8.7 Проверить большой каталог (50k) на память/время.

## 9. Syntax и edge cases правил

- [ ] 9.1 Прогнать 132 spec examples; проверить: список diff и цель ≥130/132.
- [ ] 9.2 Исправить `document-start` для block scalar/comment в начале; проверить: 1:1 как Python.
- [ ] 9.3 Исправить сообщения/позиции syntax error (`@`, `\t`, unknown escape, duplicate directives, tag URI); проверить: diff.
- [ ] 9.4 Исправить лишние/пропущенные `comments`/`comments-indentation` на spec examples; проверить: diff.
- [ ] 9.5 Исправить edge cases `brackets`/`braces` в malformed flow; проверить: diff.
- [ ] 9.6 Проверить, что 992/992 не сломан; проверить: официальный аудит.
- [ ] 9.7 Задокументировать оставшиеся расхождения в `docs/divergences.md`; проверить: каждая с repro.

## 10. Изоляция расширений

- [ ] 10.1 `--fix`/`--dry-run` не меняют default-вывод и exit code; проверить: тесты.
- [ ] 10.2 JSON-вывод доступен только по `-f json`; проверить: тест.
- [ ] 10.3 `-j`/`--color` не меняют порядок/содержимое; проверить: тест.
- [ ] 10.4 Описать расширения в `docs/compatibility.md` как не входящие в upstream-контракт.
- [ ] 10.5 Проверить, что без флагов поведение совпадает с Python; проверить: matrix.

## 11. Hardening

- [ ] 11.1 Прогнать полный корпус 2410 файлов; проверить: 0 паник, 0 false positive на py-clean.
- [ ] 11.2 Прогнать 300 файлов в differential-режиме; проверить: 100% exact или documented divergence.
- [ ] 11.3 Fuzz frontend/directives/config 8 часов; проверить: 0 crash.
- [ ] 11.4 Differential-фаззинг Python vs Rust на случайных конфигах; проверить: 10k кейсов.
- [ ] 11.5 CI matrix Linux/macOS/Windows, CRLF, не-ASCII пути, locale; проверить: зелёный.
- [ ] 11.6 Benchmark 1KB/100KB/1MB; проверить: не медленнее Python, ≥10× typical.
- [ ] 11.7 Проверить release-бинарник на отсутствие `panicked at`; проверить: corpus.
- [ ] 11.8 Проверить memory на больших файлах/каталогах.

## 12. Документация и релиз

- [ ] 12.1 Обновить `README.md`: форк, отличия, быстрый старт.
- [ ] 12.2 Обновить `docs/compatibility.md` матрицей 23 правил/опций и CLI.
- [ ] 12.3 Обновить `DIVERGENCES.md`: все отличия с repro.
- [ ] 12.4 Обновить `docs/migration.md`: замена Python yamllint.
- [ ] 12.5 Оформить ADR-0…ADR-10 и `UPSTREAM.md`.
- [ ] 12.6 Настроить cargo-dist, checksums, SBOM, Docker.
- [ ] 12.7 Настроить CI: fmt/clippy/deny/tests/oracle/fuzz/corpus/bench.
- [ ] 12.8 Финальный прогон 992/992 + CLI/config/directives + 0 panic; проверить: отчёт.
- [ ] 12.9 Юридическая проверка MIT/NOTICE и GPL-фикстур.
- [ ] 12.10 Выпустить v1.0.0.

## 13. После релиза

- [ ] 13.1 Настроить job проверки новой версии yamllint.
- [ ] 13.2 Настроить еженедельный fuzz и corpus.
- [ ] 13.3 Опубликовать политику semver/совместимости.
- [ ] 13.4 Собирать реальные конфиги и расширять корпус.

## 14. Release/Docker 0.4.1 (выполнено)

- [x] 14.1 Переименовать бинарник в `yamllint`, добавить `-v`/`-V`/`--version`; проверить: CLI-тест.
- [x] 14.2 Release matrix: Linux x86_64/aarch64/riscv64 glibc + musl static; проверить: workflow YAML.
- [x] 14.3 `Dockerfile` FROM scratch на static musl; проверить: контекст и entrypoint.
- [x] 14.4 Публикация контейнера в GHCR и Gitea/Forgejo; проверить: workflow + секреты.
- [x] 14.5 Добавить regression-тест на panic и version-тест; проверить: `cargo test`.
- [x] 14.6 Проверить 0 паник на 2428 реальных YAML; проверить: audit script.
- [x] 14.7 Проверить 988/988 официального аудита после фикса; проверить: audit output.
