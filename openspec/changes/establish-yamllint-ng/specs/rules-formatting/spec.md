# Delta for Formatting Rules

## Purpose

Определить поведение 15 правил, отвечающих за форматирование, отступы, пробелы, границы документов и длину строк. Все опции, defaults, сообщения и позиции должны совпадать с yamllint 1.38.0.

## ADDED Requirements

### Requirement: `braces`

Правило `braces` ДОЛЖНО (MUST) контролировать пробелы внутри flow-mapping `{...}` и запрещать flow-mapping целиком.

Опции: `forbid` (`false`, `true`, `non-empty`), `min-spaces-inside`/`max-spaces-inside` (`0`/`0`), `min-spaces-inside-empty`/`max-spaces-inside-empty` (`-1`/`-1`; `-1` — использовать основную опцию).

#### Scenario: Лишние пробелы
- GIVEN `map: { key: value }` и конфиг по умолчанию
- WHEN применяется `braces`
- THEN выдаётся `too many spaces inside braces` в позиции эталона

#### Scenario: `forbid: non-empty`
- GIVEN `braces: {forbid: non-empty}`
- WHEN проверяется `map: {key: value}`
- THEN выдаётся `forbidden flow mapping`

#### Scenario: Пустые скобки
- GIVEN `braces: {min-spaces-inside-empty: 1}`
- WHEN проверяется `map: {}`
- THEN выдаётся `too few spaces inside empty braces`

### Requirement: `brackets`

Правило `brackets` ДОЛЖНО (MUST) контролировать пробелы внутри flow-sequence `[...]` и запрещать flow-sequence целиком.

Опции: `forbid` (`false`, `true`, `non-empty`), `min-spaces-inside`/`max-spaces-inside` (`0`/`0`), `min-spaces-inside-empty`/`max-spaces-inside-empty` (`-1`/`-1`; `-1` — использовать основную опцию).

#### Scenario: Лишние пробелы
- GIVEN `list: [ 1, 2 ]` и конфиг по умолчанию
- WHEN применяется `brackets`
- THEN выдаётся `too many spaces inside brackets` в позиции эталона

#### Scenario: `forbid: non-empty`
- GIVEN `brackets: {forbid: non-empty}`
- WHEN проверяется `list: [1, 2]`
- THEN выдаётся `forbidden flow sequence`

#### Scenario: Вложенные flow-последовательности
- GIVEN `nested: [[1, 2], [3, 4]]`
- WHEN применяется `brackets`
- THEN диагностик нет

### Requirement: `colons`

Правило `colons` ДОЛЖНО (MUST) контролировать пробелы перед и после `:` в mapping, а также после `?` в explicit key.

Опции и значения по умолчанию:

- `max-spaces-before`: `0`;
- `max-spaces-after`: `1`.

Сообщения: `too many spaces before colon`, `too many spaces after colon`, `too many spaces after question mark`.

#### Scenario: Пробел перед двоеточием
- GIVEN `key : value`
- WHEN применяется `colons`
- THEN выдаётся `too many spaces before colon` в позиции эталона

#### Scenario: Flow-mapping
- GIVEN `map: {key:  value}`
- WHEN применяется `colons`
- THEN диагностика указывает на правильную строку и колонку

#### Scenario: Explicit key
- GIVEN `?  key`
- WHEN применяется `colons`
- THEN выдаётся `too many spaces after question mark`

### Requirement: `commas`

Правило `commas` ДОЛЖНО (MUST) контролировать пробелы перед и после запятой в flow-коллекциях.

Опции и значения по умолчанию:

- `max-spaces-before`: `0`;
- `min-spaces-after`: `1`;
- `max-spaces-after`: `1`.

Сообщения: `too many spaces before comma`, `too few spaces after comma`, `too many spaces after comma`.

#### Scenario: Нет пробела после запятой
- GIVEN `list: [1,2]`
- WHEN применяется `commas`
- THEN выдаётся `too few spaces after comma` в позиции эталона

#### Scenario: Запятая на новой строке
- GIVEN flow-коллекция, где запятая перенесена на новую строку
- WHEN применяется `commas`
- THEN поведение совпадает с эталоном

### Requirement: `comments`

Правило `comments` ДОЛЖНО (MUST) контролировать пробелы перед inline-комментарием и наличие пробела после `#`.

Опции и значения по умолчанию:

- `require-starting-space`: `true`;
- `ignore-shebangs`: `true`;
- `min-spaces-from-content`: `2` (значение `-1` отключает проверку).

Сообщения: `too few spaces before comment: expected N`, `missing starting space in comment`.

#### Scenario: Мало пробелов перед комментарием
- GIVEN `key: value # comment` и `min-spaces-from-content: 2`
- WHEN применяется `comments`
- THEN выдаётся `too few spaces before comment: expected 2`

#### Scenario: Нет пробела после решётки
- GIVEN `#comment`
- WHEN применяется `comments`
- THEN выдаётся `missing starting space in comment`

#### Scenario: Shebang
- GIVEN первая строка `#!/usr/bin/env yamllint`
- WHEN `ignore-shebangs: true`
- THEN диагностики нет

#### Scenario: Несколько решёток
- GIVEN `### comment`
- WHEN применяется `comments`
- THEN диагностики нет, если после последней `#` есть пробел

### Requirement: `comments-indentation`

Правило `comments-indentation` ДОЛЖНО (MUST) требовать, чтобы комментарии были выровнены так же, как соседний контент.

Правило не имеет пользовательских опций.

Сообщение ДОЛЖНО совпадать с эталоном: `comment not indented like content (expected N spaces, found M)`.

#### Scenario: Комментарий в списке
- GIVEN список с элементами с отступом 4 и комментарием с отступом 4
- WHEN применяется `comments-indentation`
- THEN диагностики нет

#### Scenario: Сбитый комментарий
- GIVEN элемент списка с отступом 4 и комментарий с отступом 0
- WHEN применяется `comments-indentation`
- THEN выдаётся диагностика с ожидаемым и фактическим отступом

### Requirement: `document-start`

Правило `document-start` ДОЛЖНО (MUST) требовать наличие `---` в начале каждого документа, если `present: true`, и запрещать его, если `present: false`.

Значение по умолчанию: `present: true`; уровень — `warning`; правило включено.

#### Scenario: Отсутствует `---`
- GIVEN файл `key: value`
- WHEN применяется `document-start`
- THEN выдаётся `missing document start "---"` в позиции `1:1`

#### Scenario: Несколько документов
- GIVEN файл с двумя документами, второй без `---`
- WHEN применяется `document-start`
- THEN диагностика указывает на начало второго документа

#### Scenario: `present: false`
- GIVEN `document-start: {present: false}` и файл с `---`
- WHEN применяется правило
- THEN выдаётся `found forbidden document start "---"`

### Requirement: `document-end`

Правило `document-end` ДОЛЖНО (MUST) требовать наличие `...` в конце каждого документа, если `present: true`, и запрещать его, если `present: false`.

Значение по умолчанию: `present: true`; правило выключено; уровень — `warning`.

#### Scenario: Отсутствует `...`
- GIVEN `document-end: enable` и файл `key: value`
- WHEN применяется правило
- THEN выдаётся `missing document end "..."`

#### Scenario: `present: false`
- GIVEN `document-end: {present: false}` и файл с `...`
- WHEN применяется правило
- THEN выдаётся `found forbidden document end "..."`

#### Scenario: Несколько документов
- GIVEN несколько документов с корректными `...`
- WHEN применяется правило
- THEN диагностик нет

### Requirement: `empty-lines`

Правило `empty-lines` ДОЛЖНО (MUST) ограничивать количество пустых строк в середине, начале и конце файла.

Опции и значения по умолчанию:

- `max`: `2`;
- `max-start`: `0`;
- `max-end`: `0`.

Сообщение: `too many blank lines (N > M)`.

#### Scenario: Три пустые строки подряд
- GIVEN три пустые строки между блоками и `max: 2`
- WHEN применяется правило
- THEN выдаётся одна диагностика на последней лишней строке

#### Scenario: Пустые строки в начале
- GIVEN файл начинается с двух пустых строк и `max-start: 0`
- WHEN применяется правило
- THEN выдаётся диагностика

#### Scenario: Пустые строки в конце
- GIVEN файл заканчивается двумя пустыми строками и `max-end: 0`
- WHEN применяется правило
- THEN выдаётся диагностика

### Requirement: `hyphens`

Правило `hyphens` ДОЛЖНО (MUST) контролировать количество пробелов после `-` в block sequence.

Опция `max-spaces-after` по умолчанию равна `1`.

Сообщение: `too many spaces after hyphen`.

#### Scenario: Лишние пробелы
- GIVEN `-  item` и `max-spaces-after: 1`
- WHEN применяется правило
- THEN выдаётся `too many spaces after hyphen`

#### Scenario: Вложенный список
- GIVEN корректно отформатированный вложенный список
- WHEN применяется правило
- THEN диагностик нет

### Requirement: `indentation`

Правило `indentation` ДОЛЖНО (MUST) контролировать отступы блоков, последовательностей и многострочных скаляров.

Опции и значения по умолчанию:

- `spaces`: `consistent` (целое число или `consistent`);
- `indent-sequences`: `true` (допускает `false`, `whatever`, `consistent`);
- `check-multi-line-strings`: `false`.

Сообщения: `wrong indentation: expected N but found M`, `wrong indentation: expected at least N`, `cannot infer indentation: unexpected token`.

#### Scenario: Consistent
- GIVEN файл с отступом 4 пробела, одинаковым по всему файлу, и `spaces: consistent`
- WHEN применяется правило
- THEN диагностик нет

#### Scenario: Фиксированный отступ
- GIVEN `spaces: 2` и файл с отступом 4
- WHEN применяется правило
- THEN выдаётся `wrong indentation: expected 2 but found 4`

#### Scenario: `indent-sequences: false`
- GIVEN `spaces: 2`, `indent-sequences: false` и последовательность без отступа под ключом
- WHEN применяется правило
- THEN диагностик нет

#### Scenario: `indent-sequences: whatever`
- GIVEN `indent-sequences: whatever`
- WHEN в файле встречаются и отступленные, и неотступленные последовательности
- THEN диагностик по этому признаку нет

#### Scenario: Многострочные строки
- GIVEN `check-multi-line-strings: true` и многострочный скаляр с неверным отступом
- WHEN применяется правило
- THEN выдаётся диагностика

### Requirement: `line-length`

Правило `line-length` ДОЛЖНО (MUST) ограничивать длину строки в Unicode-символах.

Опции и значения по умолчанию:

- `max`: `80`;
- `allow-non-breakable-words`: `true`;
- `allow-non-breakable-inline-mappings`: `false`.

Сообщение: `line too long (N > M characters)`.

#### Scenario: Кириллица
- GIVEN строка из 70 кириллических символов и `max: 80`
- WHEN применяется правило
- THEN диагностики нет

#### Scenario: Длинное неразрывное слово
- GIVEN строка с одним длинным словом без пробелов и `allow-non-breakable-words: true`
- WHEN применяется правило
- THEN диагностики нет

#### Scenario: Inline mapping
- GIVEN `allow-non-breakable-inline-mappings: true` и длинная строка с inline-mapping без пробелов в значении
- WHEN применяется правило
- THEN диагностики нет

#### Scenario: Комментарий с несколькими решётками
- GIVEN длинный комментарий `####...` без пробелов после решёток
- WHEN применяется правило
- THEN поведение совпадает с эталоном

### Requirement: `new-line-at-end-of-file`

Правило `new-line-at-end-of-file` ДОЛЖНО (MUST) требовать завершающий перевод строки в конце файла.

Правило не имеет пользовательских опций.

Сообщение: `no new line character at the end of file`.

#### Scenario: Нет перевода строки
- GIVEN файл `key: value` без завершающего `\n`
- WHEN применяется правило
- THEN выдаётся одна диагностика в позиции эталона

#### Scenario: Пустой файл
- GIVEN пустой файл
- WHEN применяется правило
- THEN диагностик нет

### Requirement: `new-lines`

Правило `new-lines` ДОЛЖНО (MUST) проверять тип переводов строк.

Опция `type`: `unix` (по умолчанию), `dos`, `platform`. Уровень по умолчанию — `error`.

Сообщение: `wrong new line character: expected ...`.

#### Scenario: CRLF при `type: unix`
- GIVEN файл с `\r\n` и конфиг по умолчанию
- WHEN применяется правило
- THEN выдаётся `wrong new line character: expected \n`
- AND позиция совпадает с эталоном

#### Scenario: `type: dos`
- GIVEN файл с `\r\n` и `type: dos`
- WHEN применяется правило
- THEN диагностик нет

#### Scenario: `type: platform`
- GIVEN платформа Windows и файл с `\r\n`
- WHEN применяется правило
- THEN диагностик нет

### Requirement: `trailing-spaces`

Правило `trailing-spaces` ДОЛЖНО (MUST) запрещать пробелы и табы в конце строки.

Правило не имеет пользовательских опций.

Сообщение: `trailing spaces`.

#### Scenario: Пробелы в конце
- GIVEN строка `key: value   `
- WHEN применяется правило
- THEN выдаётся `trailing spaces`

#### Scenario: Табы в конце
- GIVEN строка, заканчивающаяся табами
- WHEN применяется правило
- THEN выдаётся `trailing spaces`

#### Scenario: Пробелы внутри значения
- GIVEN строка с пробелами только внутри значения
- WHEN применяется правило
- THEN диагностик нет
