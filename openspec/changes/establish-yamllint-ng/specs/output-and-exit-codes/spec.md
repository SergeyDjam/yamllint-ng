# Delta for Output and Exit Codes

## Purpose

Определить точный текстовый вывод, порядок диагностик и коды возврата, чтобы `yamllint-ng` был взаимозаменяем в CI, pre-commit и скриптах.

## ADDED Requirements

### Requirement: Формат `parsable`

Формат `parsable` ДОЛЖЕН (MUST) печатать одну строку на диагностику в виде:

```text
<file>:<line>:<column>: [<level>] <message> (<rule>)
```

Для синтаксической ошибки ДОЛЖЕН использоваться level `error` и правило `syntax`.

#### Scenario: Lint-диагностика
- GIVEN файл `a.yaml` и диагностика `colons` на `1:4`
- WHEN используется `-f parsable`
- THEN строка ровно `a.yaml:1:4: [error] too many spaces after colon (colons)`

#### Scenario: Syntax-диагностика
- GIVEN файл с незакрытой flow-коллекцией
- WHEN используется `-f parsable`
- THEN выводится строка с `[error] syntax error: ... (syntax)`

### Requirement: Формат `standard`

Формат `standard` ДОЛЖЕН (MUST) печатать имя файла, затем строки диагностик с отступами и выравниванием, как эталон:

```text
file.yaml
  1:1       warning  missing document start "---"  (document-start)
```

Имя файла ДОЛЖНО печататься один раз, только если у файла есть диагностики.

#### Scenario: Несколько диагностик
- GIVEN файл с тремя диагностиками
- WHEN используется `-f standard`
- THEN имя файла напечатано один раз
- AND три строки выровнены по колонкам эталона

#### Scenario: Чистый файл
- GIVEN файл без диагностик
- WHEN используется `-f standard`
- THEN для него ничего не печатается

### Requirement: Формат `colored`

Формат `colored` ДОЛЖЕН (MUST) использовать те же отступы, что `standard`, и ANSI-коды:

- имя файла подчёркнуто;
- координаты приглушены;
- `warning` — жёлтый;
- `error` — красный;
- имя правила приглушено.

#### Scenario: Warning
- GIVEN диагностика уровня `warning`
- WHEN используется `-f colored`
- THEN уровень окрашен жёлтым

#### Scenario: Error
- GIVEN диагностика уровня `error`
- WHEN используется `-f colored`
- THEN уровень окрашен красным

### Requirement: Формат `github`

Формат `github` ДОЛЖЕН (MUST) печатать аннотации GitHub Actions:

```text
::group::file.yaml
::warning file=file.yaml,line=1,col=1::1:1 [rule] message
::endgroup::
```

Группа ДОЛЖНА открываться только при наличии диагностик и закрываться после последней.

#### Scenario: Одна диагностика
- GIVEN файл с одной диагностикой
- WHEN используется `-f github`
- THEN вывод содержит `::group::file.yaml`, одну аннотацию и `::endgroup::`

#### Scenario: Несколько файлов
- GIVEN два файла с диагностиками
- WHEN используется `-f github`
- THEN для каждого файла создаётся своя группа

### Requirement: Формат `auto`

Формат `auto` ДОЛЖЕН (MUST) выбирать:

1. `github`, если заданы `GITHUB_ACTIONS` и `GITHUB_WORKFLOW`;
2. `colored`, если stdout — TTY и платформа поддерживает цвет;
3. `standard` в остальных случаях.

#### Scenario: CI без TTY
- GIVEN stdout не TTY
- WHEN `-f auto`
- THEN выбран `standard`

#### Scenario: GitHub Actions
- GIVEN `GITHUB_ACTIONS=true` и `GITHUB_WORKFLOW=ci`
- WHEN `-f auto`
- THEN выбран `github`

### Requirement: Отсутствие лишнего вывода

По умолчанию CLI НЕ ДОЛЖЕН (MUST NOT) печатать прогресс, итоговые суммы, приветствие или отладочную информацию.

Дополнительный вывод ДОЛЖЕН быть доступен только по явному флагу и НЕ ДОЛЖЕН попадать в stdout при машинных форматах.

#### Scenario: Машинный формат
- GIVEN `-f parsable`
- WHEN проверяется каталог
- THEN stdout содержит только строки диагностик
- AND прогресс/суммы отсутствуют

### Requirement: Коды возврата

CLI ДОЛЖЕН (MUST) возвращать:

- `0` — проблем нет;
- `1` — есть хотя бы одна диагностика уровня `error`;
- `0` — есть только `warning` и не включён `--strict`;
- `2` — есть только `warning` и включён `--strict`;
- `1` — есть и `warning`, и `error` (в strict и без);
- `-1` (255) — ошибка конфигурации или чтения файла;
- код ошибки аргументов, совпадающий с эталоном (обычно `2`).

Максимальный уровень ДОЛЖЕН вычисляться по всем диагностикам до фильтрации `--no-warnings`.

#### Scenario: Чистый файл
- GIVEN файл без диагностик
- WHEN запуск завершён
- THEN exit code `0`

#### Scenario: Только warning
- GIVEN файл только с warning
- WHEN запуск без `--strict`
- THEN exit code `0`

#### Scenario: Только warning, strict
- GIVEN файл только с warning
- WHEN запуск с `--strict`
- THEN exit code `2`

#### Scenario: Error
- GIVEN файл с error
- WHEN запуск без `--strict`
- THEN exit code `1`

#### Scenario: Ошибка конфигурации
- GIVEN невалидный конфиг
- WHEN запуск выполняется
- THEN exit code `255`
- AND сообщение об ошибке напечатано в stderr

### Requirement: Порядок и детерминизм

Для одного и того же входа и конфига вывод ДОЛЖЕН (MUST) быть детерминированным и совпадать с эталоном, включая порядок файлов и диагностик.

Параллельная обработка НЕ ДОЛЖНА влиять на порядок вывода.

#### Scenario: Повторный запуск
- GIVEN один и тот же каталог и конфиг
- WHEN запуск выполняется дважды
- THEN вывод байт-в-байт одинаков

#### Scenario: Разное число потоков
- GIVEN запуск с разным числом рабочих потоков
- WHEN обрабатывается один и тот же каталог
- THEN порядок вывода не меняется
