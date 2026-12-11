# Delta for CLI

## Purpose

Определить командный интерфейс `yamllint-ng`, совместимый с yamllint 1.38.0 по аргументам, stdin, выбору файлов, конфигурации и кодам возврата.

## ADDED Requirements

### Requirement: Позиционные аргументы

CLI ДОЛЖЕН (MUST) принимать один или несколько путей `FILE_OR_DIR`.

Если путь — каталог, он ДОЛЖЕН обрабатываться рекурсивно с учётом `yaml-files` и `ignore`.

Если путь — файл, он ДОЛЖЕН проверяться независимо от расширения.

#### Scenario: Один файл
- GIVEN `yamllint-ng file.yaml`
- WHEN файл существует
- THEN проверяется только этот файл

#### Scenario: Каталог
- GIVEN `yamllint-ng dir/`
- WHEN в каталоге есть YAML-файлы
- THEN проверяются все подходящие файлы рекурсивно

#### Scenario: Файл без YAML-расширения
- GIVEN `yamllint-ng config.txt`, где содержимое — YAML
- WHEN файл передан явно
- THEN он проверяется

### Requirement: Чтение из stdin

CLI ДОЛЖЕН (MUST) поддерживать аргумент `-` для чтения YAML из стандартного ввода.

`-` ДОЛЖЕН быть взаимоисключающим с позиционными файлами. Имя файла в выводе ДОЛЖНО быть `stdin`.

#### Scenario: stdin
- GIVEN `printf 'a: 1\n' | yamllint-ng -`
- WHEN запуск выполняется
- THEN диагностика печатается с именем `stdin`

#### Scenario: stdin и файл одновременно
- GIVEN `yamllint-ng - file.yaml`
- WHEN запуск выполняется
- THEN CLI завершается ошибкой аргументов
- AND exit code соответствует эталону

### Requirement: Выбор конфигурации

CLI ДОЛЖЕН (MUST) поддерживать:

- `-c/--config-file <path>`;
- `-d/--config-data <yaml>`;
- `--config-file` и `--config-data` взаимоисключающи.

При отсутствии обоих ДОЛЖЕН работать автопоиск конфигурации.

#### Scenario: `-c`
- GIVEN `yamllint-ng -c custom.yml file.yaml`
- WHEN `custom.yml` существует
- THEN используется только он

#### Scenario: `-d`
- GIVEN `yamllint-ng -d relaxed file.yaml`
- WHEN запуск выполняется
- THEN используется встроенный `relaxed`

#### Scenario: Оба флага
- GIVEN `yamllint-ng -c a.yml -d relaxed file.yaml`
- WHEN запуск выполняется
- THEN CLI завершается ошибкой аргументов

### Requirement: `--list-files`

CLI ДОЛЖЕН (MUST) поддерживать `--list-files`, который печатает файлы, подлежащие проверке, и завершается с кодом `0`, не выполняя линтинг.

Список ДОЛЖЕН учитывать `yaml-files` и `ignore`.

#### Scenario: Список файлов
- GIVEN каталог с `a.yaml`, `b.yml`, `ignore.txt`
- WHEN выполняется `--list-files dir/`
- THEN печатаются `a.yaml` и `b.yml`
- AND `ignore.txt` не печатается
- AND exit code равен `0`

#### Scenario: Исключённый файл
- GIVEN `ignore: "generated/"`
- WHEN выполняется `--list-files .`
- THEN файлы из `generated/` отсутствуют в выводе

### Requirement: Формат вывода

CLI ДОЛЖЕН (MUST) поддерживать `-f/--format` со значениями:

- `parsable`;
- `standard`;
- `colored`;
- `github`;
- `auto` (по умолчанию).

#### Scenario: parsable
- GIVEN `-f parsable`
- WHEN есть диагностика
- THEN строка имеет вид `file:line:column: [level] message (rule)`

#### Scenario: github
- GIVEN `-f github`
- WHEN есть диагностика
- THEN вывод содержит `::group::`, `::warning`/`::error` и `::endgroup::`

#### Scenario: auto в GitHub Actions
- GIVEN переменные `GITHUB_ACTIONS` и `GITHUB_WORKFLOW`
- AND `-f auto`
- WHEN есть диагностика
- THEN выбран формат `github`

#### Scenario: auto в TTY
- GIVEN stdout — TTY и нет GitHub Actions
- WHEN `-f auto`
- THEN выбран формат `colored`

### Requirement: `--strict` и `--no-warnings`

CLI ДОЛЖЕН (MUST) поддерживать `-s/--strict` и `--no-warnings`.

`--strict` меняет exit code для warning-only файлов на `2`.

`--no-warnings` подавляет печать warning-диагностик, но не меняет вычисление максимального уровня так, как это делает эталон.

#### Scenario: `--no-warnings`
- GIVEN файл только с warning
- WHEN запуск с `--no-warnings`
- THEN warning не печатается
- AND exit code совпадает с эталоном

#### Scenario: strict и no-warnings
- GIVEN файл только с warning
- WHEN запуск с `--strict --no-warnings`
- THEN exit code совпадает с эталоном (ожидается `2`)

### Requirement: Версия и справка

CLI ДОЛЖЕН (MUST) поддерживать `-v/--version` и `-h/--help`.

`-v` ДОЛЖЕН означать версию, а не verbose-режим.

#### Scenario: Версия
- GIVEN `yamllint-ng -v`
- WHEN запуск выполняется
- THEN печатается версия продукта и версия совместимого yamllint
- AND exit code равен `0`

#### Scenario: Справка
- GIVEN `yamllint-ng --help`
- WHEN запуск выполняется
- THEN печатается список всех поддерживаемых аргументов
- AND exit code равен `0`

### Requirement: Ошибки аргументов

CLI ДОЛЖЕН (MUST) завершаться с ненулевым кодом и понятным сообщением при:

- неизвестном флаге;
- неизвестном значении `--format`;
- отсутствии пути;
- одновременном `-` и файлах;
- одновременных `-c` и `-d`;
- несуществующем файле конфигурации.

Код возврата ДОЛЖЕН совпадать с эталоном.

#### Scenario: Неизвестный формат
- GIVEN `yamllint-ng -f xml file.yaml`
- WHEN запуск выполняется
- THEN печатается ошибка о недопустимом значении
- AND exit code соответствует эталону

#### Scenario: Нет аргументов
- GIVEN `yamllint-ng` без аргументов
- WHEN запуск выполняется
- THEN печатается ошибка об отсутствии путей
- AND exit code соответствует эталону

### Requirement: Расширения CLI

Любые расширения сверх CLI эталона ДОЛЖНЫ (MUST) быть явно именованы, выключены по умолчанию и НЕ ДОЛЖНЫ менять поведение без соответствующего флага.

#### Scenario: Autofix
- GIVEN запуск без флага autofix
- WHEN файл содержит исправимые проблемы
- THEN файл не изменяется
- AND поведение совпадает с эталоном
