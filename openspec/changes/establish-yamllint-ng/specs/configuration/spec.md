# Delta for Configuration

## Purpose

Обеспечить полную совместимость с конфигурационной моделью yamllint 1.38.0: поиск файла, `extends`, валидация, исключения, шаблоны YAML-файлов и per-rule настройки.

## ADDED Requirements

### Requirement: Источники конфигурации

Система ДОЛЖНА (MUST) поддерживать все источники конфигурации эталона: `-c`, `-d`, файлы `.yamllint`/`.yamllint.yaml`/`.yamllint.yml`, `YAMLLINT_CONFIG_FILE`, XDG-конфиг и встроенный `default`.

#### Scenario: `.yamllint.yaml` в родительском каталоге
- GIVEN текущий каталог не содержит конфига
- AND в родительском каталоге есть `.yamllint.yaml`
- WHEN запускается линтер
- THEN используется этот файл
- AND поведение совпадает с эталоном

#### Scenario: Переменная окружения
- GIVEN установлена `YAMLLINT_CONFIG_FILE=/tmp/custom.yml`
- AND в текущем каталоге нет `.yamllint*`
- WHEN запускается линтер
- THEN используется `/tmp/custom.yml`

#### Scenario: XDG-конфиг
- GIVEN `XDG_CONFIG_HOME=/tmp/xdg` и файл `/tmp/xdg/yamllint/config` существует
- WHEN нет более приоритетного источника
- THEN используется этот файл

### Requirement: Приоритет и остановка поиска

Система ДОЛЖНА (MUST) выбирать источник в порядке: `-c`, `-d`, проектный `.yamllint*`, `YAMLLINT_CONFIG_FILE`, XDG, `default`. Поиск вверх по дереву ДОЛЖЕН (MUST) прекращаться в домашнем каталоге пользователя или в корне файловой системы.

#### Scenario: Приоритет `-c`
- GIVEN одновременно есть `-c custom.yml` и `.yamllint` в текущем каталоге
- WHEN запускается линтер
- THEN используется `custom.yml`

#### Scenario: Остановка на домашнем каталоге
- GIVEN конфиг существует только выше домашнего каталога
- WHEN запускается линтер из домашнего каталога
- THEN поиск прекращается и используется следующий источник или `default`

### Requirement: `extends` и слияние конфигураций

Система ДОЛЖНА (MUST) поддерживать `extends` со значениями `default`, `relaxed`, именем встроенного конфига или путём к файлу.

Слияние ДОЛЖНО быть рекурсивным: дочерние настройки переопределяют базовые, не указанные — наследуются. Циклы `extends` ДОЛЖНЫ обнаруживаться и приводить к ошибке конфигурации.

#### Scenario: `extends: default` с изменением одного правила
- GIVEN `extends: default` и `rules.line-length.max: 120`
- WHEN проверяется строка длиной 100 символов
- THEN `line-length` не срабатывает
- AND остальные правила `default` продолжают работать

#### Scenario: `extends: relaxed`
- GIVEN `extends: relaxed`
- WHEN проверяется файл с `foo: yes` и без `---`
- THEN `document-start`, `truthy`, `comments` и `comments-indentation` не срабатывают
- AND `braces`/`brackets` имеют `max-spaces-inside: 1`

#### Scenario: Цикл extends
- GIVEN конфиг A extends B, а B extends A
- WHEN конфиг загружается
- THEN выдаётся ошибка конфигурации
- AND процесс завершается с ненулевым кодом

### Requirement: Валидация структуры конфигурации

Система ДОЛЖНА (MUST) проверять, что корень конфигурации и `rules` являются mapping, значение правила — `enable`, `disable` или mapping, а имя правила известно.

#### Scenario: Неизвестное правило
- GIVEN конфигурация `rules: {unknown-rule: enable}`
- WHEN конфиг загружается
- THEN выдаётся ошибка с именем неизвестного правила
- AND exit code ненулевой

#### Scenario: `rules` не mapping
- GIVEN конфигурация `rules: [line-length]`
- WHEN конфиг загружается
- THEN выдаётся ошибка о неверном типе `rules`

### Requirement: Валидация опций и взаимоисключений

Система ДОЛЖНА (MUST) проверять имена опций, их типы и допустимые значения, а также запрещать одновременное использование `ignore` и `ignore-from-file` и конфликт `required` с `extra-allowed`/`extra-required`.

Сообщения об ошибках ДОЛЖНЫ (MUST) совпадать с эталоном по смыслу и, где возможно, по тексту.

#### Scenario: Неверный тип опции
- GIVEN `rules: {line-length: {max: "80"}}`
- WHEN конфиг загружается
- THEN выдаётся ошибка о неверном типе
- AND текст содержит имя опции и правила

#### Scenario: Взаимоисключающие ignore
- GIVEN конфигурация одновременно с `ignore` и `ignore-from-file`
- WHEN конфиг загружается
- THEN выдаётся ошибка
- AND ни один файл не проверяется

#### Scenario: Конфликт quoted-strings
- GIVEN `required: true` и непустой `extra-allowed`
- WHEN конфиг загружается
- THEN выдаётся ошибка о конфликте опций

### Requirement: `enable` / `disable` и уровни

Система ДОЛЖНА (MUST) поддерживать сокращения `enable` и `disable`, а также `level: error|warning` для каждого правила.

Правило, отключённое в конфиге, НЕ ДОЛЖНО выполняться. Правило с `level: warning` ДОЛЖНО выдавать диагностики уровня `warning` и влиять на exit code по правилам strict.

#### Scenario: Отключение правила
- GIVEN `rules: {truthy: disable}`
- WHEN проверяется `foo: yes`
- THEN диагностика `truthy` отсутствует

#### Scenario: Warning-уровень
- GIVEN `rules: {line-length: {max: 20, level: warning}}`
- WHEN проверяется длинная строка
- THEN диагностика имеет уровень `warning`
- AND без `--strict` exit code равен `0`, если других ошибок нет

### Requirement: Исключение файлов и каталогов

Система ДОЛЖНА (MUST) поддерживать:

- `ignore` — строка или список gitignore-шаблонов;
- `ignore-from-file` — один файл или список файлов с шаблонами;
- per-rule `ignore` и `ignore-from-file`;
- отрицательные шаблоны (`!pattern`) и семантику gitignore/pathspec.

Исключённые файлы НЕ ДОЛЖНЫ проверяться. Для per-rule исключения правило пропускается только для указанных файлов, остальные правила продолжают работать.

#### Scenario: Глобальный ignore
- GIVEN `ignore: "generated/"` и файл `generated/schema.yaml`
- WHEN каталог проверяется рекурсивно
- THEN файл не проверяется
- AND не появляется в `--list-files`

#### Scenario: Отрицательный шаблон
- GIVEN `ignore: ["*.yaml", "!keep.yaml"]`
- WHEN каталог проверяется
- THEN все `.yaml` исключены, кроме `keep.yaml`

#### Scenario: Per-rule ignore
- GIVEN `rules.trailing-spaces.ignore: "legacy/*"`
- AND файл `legacy/old.yaml` с trailing spaces
- WHEN файл проверяется
- THEN `trailing-spaces` не срабатывает
- AND другие правила срабатывают как обычно

### Requirement: `yaml-files`

Система ДОЛЖНА (MUST) использовать `yaml-files` (gitignore-шаблоны по basename) для определения того, какие файлы считать YAML при рекурсивном обходе.

По умолчанию ДОЛЖНЫ использоваться `*.yaml`, `*.yml`, `.yamllint`.

#### Scenario: Пользовательский шаблон
- GIVEN `yaml-files: ["*.yaml", "*.yaml.j2"]`
- WHEN каталог содержит `play.yaml.j2`
- THEN файл включается в проверку

#### Scenario: `.yamllint` как YAML-файл
- GIVEN каталог содержит файл `.yamllint`
- WHEN выполняется рекурсивный обход с конфигом по умолчанию
- THEN `.yamllint` включается в список файлов для проверки

### Requirement: `locale` и сортировка ключей

Система ДОЛЖНА (MUST) поддерживать ключ `locale` и использовать выбранную локаль для `key-ordering` так же, как эталон.

Если локаль недоступна в системе, поведение ДОЛЖНО быть предсказуемым и совпадать с эталоном либо быть задокументировано как расхождение.

#### Scenario: Локаль влияет на порядок
- GIVEN `locale: en_US.UTF-8` и ключи, которые по-разному сортируются в C и en_US
- WHEN применяется `key-ordering`
- THEN порядок и диагностика совпадают с эталоном

### Requirement: `-d/--config-data`

Система ДОЛЖНА (MUST) принимать YAML-конфигурацию строкой через `-d`, включая сокращённые значения `default` и `relaxed`, а также выражение вида `{extends: relaxed, rules: {...}}`.

#### Scenario: Сокращённое значение
- GIVEN `-d relaxed`
- WHEN проверяется файл
- THEN используется встроенный конфиг `relaxed`

#### Scenario: Inline YAML
- GIVEN `-d "{extends: default, rules: {line-length: {max: 120}}}"`
- WHEN проверяется длинная строка
- THEN применяется `max: 120`
