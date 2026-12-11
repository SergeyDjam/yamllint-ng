# Delta for Semantic Rules

## Purpose

Определить поведение 8 правил, проверяющих смысловые особенности YAML: anchors, дубликаты и порядок ключей, пустые и специальные значения, octal, кавычки и truthy.

## ADDED Requirements

### Requirement: `anchors`

Правило `anchors` ДОЛЖНО (MUST) обнаруживать необъявленные alias, дублированные anchors и неиспользуемые anchors.

Опции и значения по умолчанию:

- `forbid-undeclared-aliases`: `true`;
- `forbid-duplicated-anchors`: `false`;
- `forbid-unused-anchors`: `false`.

Сообщения: `found undeclared alias "name"`, `found duplicated anchor "name"`, `found unused anchor "name"`.

Состояние anchors ДОЛЖНО сбрасываться на границах документов.

#### Scenario: Необъявленный alias
- GIVEN `value: *missing`
- WHEN применяется правило
- THEN выдаётся `found undeclared alias "missing"`

#### Scenario: Дублированный anchor
- GIVEN `forbid-duplicated-anchors: true` и два anchor с одним именем
- WHEN применяется правило
- THEN выдаётся `found duplicated anchor "name"`

#### Scenario: Неиспользуемый anchor
- GIVEN `forbid-unused-anchors: true` и anchor без alias
- WHEN применяется правило
- THEN выдаётся `found unused anchor "name"`

#### Scenario: Несколько документов
- GIVEN два документа, каждый со своим anchor `defaults`
- WHEN применяется правило
- THEN anchor первого документа не считается дубликатом во втором

### Requirement: `key-duplicates`

Правило `key-duplicates` ДОЛЖНО (MUST) обнаруживать повторяющиеся ключи в одном mapping.

Опция `forbid-duplicated-merge-keys` по умолчанию `false`. Ключ `<<` (merge key) не считается дубликатом, если опция не включена.

Сообщение: `duplication of key "name" in mapping`.

#### Scenario: Повтор ключа
- GIVEN mapping с двумя ключами `key`
- WHEN применяется правило
- THEN выдаётся одна диагностика на втором ключе

#### Scenario: Merge key
- GIVEN два ключа `<<` и `forbid-duplicated-merge-keys: false`
- WHEN применяется правило
- THEN диагностики нет

#### Scenario: Merge key запрещён
- GIVEN два ключа `<<` и `forbid-duplicated-merge-keys: true`
- WHEN применяется правило
- THEN выдаётся диагностика

#### Scenario: Разные уровни вложенности
- GIVEN одинаковый ключ во вложенных mapping разного уровня
- WHEN применяется правило
- THEN диагностики нет

### Requirement: `key-ordering`

Правило `key-ordering` ДОЛЖНО (MUST) требовать алфавитный порядок ключей внутри mapping.

Опция `ignored-keys` — список regex-шаблонов; ключи, совпавшие с любым шаблоном, не участвуют в проверке. По умолчанию список пуст.

Сортировка ДОЛЖНА учитывать `locale` конфигурации.

Сообщение: `wrong ordering of key "name" in mapping`.

#### Scenario: Нарушенный порядок
- GIVEN mapping с ключами `b`, затем `a`
- WHEN применяется правило
- THEN выдаётся `wrong ordering of key "a" in mapping`

#### Scenario: Игнорируемый ключ
- GIVEN `ignored-keys: ["^x-"]` и ключи `x-custom`, `name`
- WHEN применяется правило
- THEN `x-custom` не влияет на порядок

#### Scenario: Вложенные mapping
- GIVEN вложенные mapping, каждый отсортирован независимо
- WHEN применяется правило
- THEN проверка выполняется для каждого mapping отдельно

#### Scenario: Локаль
- GIVEN `locale`, влияющая на сортировку, и ключи, порядок которых зависит от локали
- WHEN применяется правило
- THEN результат совпадает с эталоном

### Requirement: `empty-values`

Правило `empty-values` ДОЛЖНО (MUST) запрещать пустые значения в block mapping, flow mapping и block sequence.

Опции и значения по умолчанию:

- `forbid-in-block-mappings`: `true`;
- `forbid-in-flow-mappings`: `true`;
- `forbid-in-block-sequences`: `true`.

Сообщения: `empty value in block mapping`, `empty value in flow mapping`, `empty value in block sequence`.

#### Scenario: Пустое значение в block mapping
- GIVEN `key:`
- WHEN применяется правило
- THEN выдаётся `empty value in block mapping`

#### Scenario: Пустое значение в flow mapping
- GIVEN `map: {key: }`
- WHEN применяется правило
- THEN выдаётся `empty value in flow mapping`

#### Scenario: Пустой элемент sequence
- GIVEN `-`
- WHEN применяется правило
- THEN выдаётся `empty value in block sequence`

#### Scenario: Отключение одного режима
- GIVEN `forbid-in-block-mappings: false`
- WHEN проверяется `key:`
- THEN диагностики по block mapping нет

### Requirement: `float-values`

Правило `float-values` ДОЛЖНО (MUST) контролировать специальные и неоднозначные записи чисел с плавающей точкой.

Опции и значения по умолчанию:

- `require-numeral-before-decimal`: `false`;
- `forbid-scientific-notation`: `false`;
- `forbid-nan`: `false`;
- `forbid-inf`: `false`.

Сообщения ДОЛЖНЫ соответствовать эталону для `.5`, `1e3`, `.NaN`, `.inf` и их вариантов.

#### Scenario: `.NaN`
- GIVEN `value: .NaN` и `forbid-nan: true`
- WHEN применяется правило
- THEN выдаётся диагностика

#### Scenario: `.inf`
- GIVEN `value: .inf` и `forbid-inf: true`
- WHEN применяется правило
- THEN выдаётся диагностика

#### Scenario: Число без цифры перед точкой
- GIVEN `value: .5` и `require-numeral-before-decimal: true`
- WHEN применяется правило
- THEN выдаётся диагностика

#### Scenario: Строка содержит запрещённый текст
- GIVEN `value: "text .inf text"` и `forbid-inf: true`
- WHEN применяется правило
- THEN диагностики нет (это строка, а не число)

### Requirement: `octal-values`

Правило `octal-values` ДОЛЖНО (MUST) запрещать неявные и явные octal-значения.

Опции и значения по умолчанию:

- `forbid-implicit-octal`: `true`;
- `forbid-explicit-octal`: `true`.

Сообщения: `forbidden implicit octal value "0755"`, `forbidden explicit octal value "0o755"`.

#### Scenario: Неявный octal
- GIVEN `mode: 0755`
- WHEN применяется правило
- THEN выдаётся `forbidden implicit octal value "0755"`

#### Scenario: Явный octal
- GIVEN `mode: 0o755`
- WHEN применяется правило
- THEN выдаётся `forbidden explicit octal value "0o755"`

#### Scenario: Восьмёрка и девятка
- GIVEN `value: 089`
- WHEN применяется правило
- THEN диагностики нет, так как это не octal

#### Scenario: Явный тег
- GIVEN `value: !!int 0755`
- WHEN применяется правило
- THEN поведение совпадает с эталоном (тег учитывается)

### Requirement: `quoted-strings`

Правило `quoted-strings` ДОЛЖНО (MUST) контролировать необходимость и тип кавычек для строк.

Опции: `quote-type` (`any`, `single`, `double`, `consistent`), `required` (`true`, `false`, `only-when-needed`), `extra-required`/`extra-allowed` (`[]`, regex), `allow-quoted-quotes`/`check-keys` (`false`).

Правило ДОЛЖНО (MUST) игнорировать числа, boolean, null, явные теги, multi-line `|`/`>` и (по умолчанию) ключи.

#### Scenario: `required: true`
- GIVEN `quoted-strings: enable` и `value: text`
- WHEN применяется правило
- THEN выдаётся `string value is not quoted with any quotes`

#### Scenario: `only-when-needed`
- GIVEN `required: only-when-needed` и `value: "text"`
- WHEN применяется правило
- THEN выдаётся `string value is redundantly quoted with any quotes`

#### Scenario: `quote-type: single`
- GIVEN `quote-type: single` и `value: "text"`
- WHEN применяется правило
- THEN выдаётся диагностика о неверном типе кавычек

#### Scenario: `quote-type: consistent`
- GIVEN `quote-type: consistent`, первая строка использует `"`, вторая — `'`
- WHEN применяется правило
- THEN вторая строка получает диагностику

#### Scenario: `check-keys: true`
- GIVEN `check-keys: true` и незакавыченный ключ
- WHEN применяется правило
- THEN выдаётся диагностика для ключа

#### Scenario: `extra-required`
- GIVEN `required: false`, `extra-required: ["^secret:"]` и значение `secret: abc`
- WHEN применяется правило
- THEN выдаётся диагностика о необходимости кавычек

#### Scenario: `allow-quoted-quotes`
- GIVEN `allow-quoted-quotes: true` и строка, содержащая кавычки другого типа
- WHEN применяется правило
- THEN диагностики о типе кавычек нет

### Requirement: `truthy`

Правило `truthy` ДОЛЖНО (MUST) запрещать неоднозначные truthy-значения, кроме разрешённых.

Опции: `allowed-values` (`['true', 'false']`), `check-keys` (`true`). Набор запрещённых значений зависит от версии YAML: 1.1 — `yes/no/on/off` с регистрами, 1.2 — только `true/false` с регистрами.

Правило ДОЛЖНО (MUST) игнорировать явные теги (`!!str`, `!!bool`), строки в кавычках и, при `check-keys: false`, ключи.

#### Scenario: YAML 1.1
- GIVEN `value: yes`
- WHEN применяется правило
- THEN выдаётся диагностика

#### Scenario: YAML 1.2
- GIVEN `%YAML 1.2` и `value: yes`
- WHEN применяется правило
- THEN диагностики нет

#### Scenario: Число
- GIVEN `value: 1`
- WHEN применяется правило
- THEN диагностики нет

#### Scenario: Ключ
- GIVEN `yes: value` и `check-keys: false`
- WHEN применяется правило
- THEN диагностики нет

#### Scenario: Явный тег
- GIVEN `value: !!str yes`
- WHEN применяется правило
- THEN диагностики нет

#### Scenario: Строка в кавычках
- GIVEN `value: "yes"`
- WHEN применяется правило
- THEN диагностики нет

#### Scenario: Комментарий
- GIVEN `# yes` в комментарии
- WHEN применяется правило
- THEN диагностики нет
