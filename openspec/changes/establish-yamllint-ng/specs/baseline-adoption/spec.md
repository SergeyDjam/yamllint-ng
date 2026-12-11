# Delta for Baseline Adoption

## Purpose

Зафиксировать `hiromaily/yaml-lint-rs` 0.4.0 как базу `yamllint-ng`, сохранить его сильные стороны (992/992 правил) и управляемо заменить слабые (паники, директивы, CLI, конфиг, IO, вывод).

## ADDED Requirements

### Requirement: Зафиксированная база и происхождение

Проект ДОЛЖЕН (MUST) быть форком `hiromaily/yaml-lint-rs` 0.4.0 на commit `b31d4c3` с сохранением MIT-лицензии, авторства и `NOTICE`.

Версия базы и commit ДОЛЖНЫ (MUST) быть указаны в `UPSTREAM.md` и доступны в `--version` или документации.

#### Scenario: Проверка происхождения
- GIVEN пользователь открывает репозиторий `yamllint-ng`
- WHEN он читает `UPSTREAM.md`
- THEN он видит upstream-репозиторий, commit, версию и дату форка
- AND видит MIT-лицензию и NOTICE

#### Scenario: Сборка из форка
- GIVEN чистый checkout `yamllint-ng`
- WHEN выполняется `cargo build --release`
- THEN сборка не требует исходников Python
- AND версия бинарника содержит `yamllint-ng`

### Requirement: Сохранение 992/992

Любое изменение в форке ДОЛЖНО (MUST) сохранять 992/992 совпадений официального аудита yamllint 1.38.0.

Если изменение ломает хотя бы одну фикстуру, оно НЕ ДОЛЖНО (MUST NOT) быть принято без явного documented divergence.

#### Scenario: Изменение директив
- GIVEN реализуются блочные директивы
- WHEN запускается официальный аудит
- THEN все 992 фикстуры по-прежнему совпадают

#### Scenario: Регрессия
- GIVEN изменение ломает одну rule-фикстуру
- WHEN CI запускает аудит
- THEN сборка блокируется
- AND отчёт указывает правило, позицию и сообщение

### Requirement: Ноль паник на корпусе базы

Проект ДОЛЖЕН (MUST) устранить паники, воспроизведённые в `BASELINE-AUDIT.md`: 43 файла из 2410 реальных YAML.

Те же 43 файла ДОЛЖНЫ (MUST) быть включены в регрессионный корпус.

#### Scenario: Падающий файл
- GIVEN файл из `tests/corpus/panics/`
- WHEN он проверяется release-бинарником
- THEN процесс завершается с кодом 0/1/2
- AND не содержит `panicked at`
- AND диагностики совпадают с Python

#### Scenario: Новый panic
- GIVEN fuzz или corpus находит panic
- WHEN CI запускается
- THEN сборка блокируется
- AND файл добавляется в регрессионный корпус

### Requirement: Замена слабых компонентов без переписывания правил

Стратегия ДОЛЖНА (MUST) сохранять 23 правила, `RuleRegistry`, `Linter` и vendored `yaml-rust2`, заменяя только компоненты, перечисленные в `BASELINE-AUDIT.md`.

Переписывание правил НЕ ДОЛЖНО (MUST NOT) быть обязательным условием для добавления CLI/config/directives/IO.

#### Scenario: Добавление stdin
- GIVEN реализуется stdin
- WHEN изменение затрагивает CLI и IO
- THEN правила и scanner/parser не меняются
- AND 992/992 сохраняется

#### Scenario: Исправление директив
- GIVEN реализуются `disable`/`enable`
- WHEN изменение затрагивает только directives
- THEN 23 правила не переписываются
- AND upstream rule-фикстуры остаются зелёными

### Requirement: Изоляция расширений

Расширения, которых нет в Python yamllint (`--fix`, `--dry-run`, `-j/--jobs`, `--color`, JSON), ДОЛЖНЫ (MUST) быть opt-in и НЕ ДОЛЖНЫ (MUST NOT) менять default-поведение, вывод или exit code.

#### Scenario: Запуск без расширений
- GIVEN запуск без `--fix`, `-j`, `--color`, JSON
- WHEN проверяется файл
- THEN вывод и exit code совпадают с Python

#### Scenario: JSON
- GIVEN запуск с `-f json`
- WHEN есть диагностики
- THEN выводится JSON
- AND default `standard`/`parsable` не меняются

### Requirement: Совместимость с upstream при merge

Форк ДОЛЖЕН (MUST) сохранять структуру `core/` и `cli/`, чтобы изменения upstream можно было периодически вливать.

Изменения ДОЛЖНЫ (MUST) быть сгруппированы по темам (panic, directives, config, CLI, IO, output), чтобы уменьшить конфликты.

#### Scenario: Обновление upstream
- GIVEN upstream выпустил 0.5.0
- WHEN выполняется merge
- THEN конфликты ограничены затронутыми темами
- AND после merge запускается 992/992 + corpus

#### Scenario: Тематический патч
- GIVEN исправление паники
- WHEN оно оформляется
- THEN оно не смешано с переименованием или рефакторингом CLI
- AND может быть отревьюено отдельно

### Requirement: Воспроизводимый baseline-аудит

Проект ДОЛЖЕН (MUST) содержать скрипты/инструкции, воспроизводящие цифры `BASELINE-AUDIT.md`: официальный аудит 992, 132 spec examples, 300 реальных файлов, 2410 файлов на паники.

#### Scenario: Повторный аудит
- GIVEN новый разработчик
- WHEN он выполняет команды из `BASELINE-AUDIT.md`
- THEN получает те же категории расхождений и 43 panic-файла
- AND может сравнить с текущим состоянием
