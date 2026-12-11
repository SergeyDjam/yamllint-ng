# Delta for Quality and Release

## Purpose

Определить, как совместимость и надёжность измеряются, какие проверки блокируют релиз и как продукт поставляется пользователям.

## ADDED Requirements

### Requirement: Oracle-инфраструктура

Проект ДОЛЖЕН (MUST) содержать воспроизводимую тестовую инфраструктуру, которая:

- устанавливает Python yamllint 1.38.0 в изолированное окружение;
- запускает эталон на заданном файле/конфиге/аргументах;
- сравнивает диагностики `yamllint-ng` с эталоном;
- печатает читаемый diff и минимальный repro.

Инфраструктура НЕ ДОЛЖНА входить в релизный бинарник и НЕ ДОЛЖНА требовать Python в runtime.

#### Scenario: Локальный запуск
- GIVEN разработчик клонировал репозиторий
- WHEN он запускает `cargo xtask oracle`
- THEN создаётся окружение с эталоном
- AND выводятся расхождения по тестовому корпусу

### Requirement: 100% replay upstream-фикстур

CI ДОЛЖЕН (MUST) прогонять все rule-фикстуры, config-тесты, CLI-тесты и syntax-тесты yamllint 1.38.0.

Релиз НЕ ДОЛЖЕН собираться, если хотя бы одна фикстура расходится по `(line, column, level, rule, message)`.

#### Scenario: Rule-фикстуры
- GIVEN 992 upstream-фикстуры
- WHEN запускается parity-job
- THEN все 992 совпадают
- AND отчёт содержит разбивку по правилам

#### Scenario: Config-тесты
- GIVEN upstream-тесты конфигурации
- WHEN запускается parity-job
- THEN все проходят

#### Scenario: Syntax-тесты
- GIVEN upstream-тесты синтаксических ошибок
- WHEN запускается parity-job
- THEN все проходят

### Requirement: Дифференциальный фаззинг

Проект ДОЛЖЕН (MUST) иметь fuzz-цели, которые подают произвольные байты, YAML-документы и конфиги на вход frontend и rule engine.

Fuzz ДОЛЖЕН проверять как минимум:

- отсутствие panic;
- отсутствие выхода за границы;
- отсутствие зависаний;
- отсутствие расхождений с oracle на валидных входах (где oracle применим).

#### Scenario: Ночной fuzz
- GIVEN fuzz-кампания длится 8 часов
- WHEN она завершается
- THEN нет ни одного crash
- AND все найденные расхождения минимизированы и заведены как задачи

### Requirement: Реальный корпус

Проект ДОЛЖЕН (MUST) поддерживать лицензионно чистый корпус реальных YAML-файлов: Ansible, GitHub Actions, GitLab CI, Kubernetes, Helm, OpenAPI.

Для каждого файла ДОЛЖЕН храниться конфиг, с которым эталон считает его чистым.

#### Scenario: Нулевой false positive
- GIVEN файл из корпуса, чистый для эталона
- WHEN он проверяется `yamllint-ng`
- THEN диагностик нет

#### Scenario: Регрессия на реальном файле
- GIVEN ранее исправленный файл снова даёт диагностику
- WHEN запускается corpus-job
- THEN CI падает
- AND указывает файл и правило

### Requirement: Кросс-платформенный CI

CI ДОЛЖЕН (MUST) собирать и тестировать проект на Linux, macOS и Windows, включая:

- CRLF и LF;
- не-ASCII пути и содержимое;
- разные locale;
- 32/64-битные различия, где применимо.

#### Scenario: Windows
- GIVEN Windows runner
- WHEN запускаются тесты
- THEN все parity- и unit-тесты проходят
- AND `new-lines: platform` ведёт себя как эталон

#### Scenario: macOS
- GIVEN macOS runner
- WHEN запускаются тесты
- THEN все тесты проходят

#### Scenario: Locale-фикстуры
- GIVEN Linux CI с установленным `en_US.UTF-8`
- WHEN запускается официальный аудит
- THEN 4 key-ordering locale-фикстуры не пропускаются
- AND итог равен 992/992

### Requirement: Производительность

Проект ДОЛЖЕН (MUST) иметь бенчмарки на файлах 1 КБ, 100 КБ и 1 МБ и сравнение с Python-эталоном.

Целевой показатель: `yamllint-ng` не медленнее Python и желательно ≥10× быстрее на типовом файле.

#### Scenario: Типовой файл
- GIVEN файл 100 КБ
- WHEN сравниваются оба инструмента
- THEN `yamllint-ng` быстрее эталона
- AND результат корректен

#### Scenario: Регрессия
- GIVEN изменение ухудшило benchmark более чем на 10%
- WHEN CI сравнивает с baseline
- THEN сборка помечается как регрессия
- AND требует обоснования

### Requirement: Отсутствие паник в release

Release-сборка НЕ ДОЛЖНА (MUST NOT) содержать путей, приводящих к panic на пользовательском вводе.

Все `unwrap`/`expect`/индексация ДОЛЖНЫ быть проверены или заменены на безопасные операции; критические места покрыты fuzz-тестами.

#### Scenario: Битый файл
- GIVEN произвольный битый YAML из корпуса
- WHEN запускается release-бинарник
- THEN процесс завершается с диагностикой/ошибкой
- AND не печатает `panicked at`

### Requirement: Упаковка и поставка

Релиз ДОЛЖЕН (MUST) включать Linux-артефакты для x86_64, aarch64 и riscv64 в двух вариантах libc: glibc и static musl.

Артефакты ДОЛЖНЫ (MUST) иметь единый формат `yamllint-<version>-linux-<arch>-<libc>.tar.gz` и `.sha256`.

#### Scenario: Матрица релиза
- GIVEN тег `v0.4.1`
- WHEN запускается release workflow
- THEN публикуются шесть Linux-архивов: x86_64/aarch64/riscv64 × glibc/musl-static
- AND для каждого есть checksum

#### Scenario: Static musl
- GIVEN артефакт `linux-x86_64-musl-static`
- WHEN он распаковывается
- THEN бинарник не имеет динамических зависимостей
- AND запускается в `scratch`-контейнере

### Requirement: Контейнерный образ

Проект ДОЛЖЕН (MUST) собирать `FROM scratch` образ только из static musl-бинарника.

Образ ДОЛЖЕН (MUST) публиковаться multi-arch (`linux/amd64`, `linux/arm64`, `linux/riscv64`) в GitHub Container Registry и, при наличии секретов, в Gitea/Forgejo registry.

#### Scenario: GHCR
- GIVEN тег `v0.4.1` и `GITHUB_TOKEN` с `packages: write`
- WHEN контейнерный job завершён
- THEN доступны теги `ghcr.io/<owner>/<repo>:0.4.1` и `:latest`

#### Scenario: Gitea/Forgejo
- GIVEN заданы `GITEA_REGISTRY`, `GITEA_USERNAME`, `GITEA_TOKEN`
- WHEN контейнерный job завершён
- THEN образ доступен в `<GITEA_REGISTRY>/<owner>/<repo>:0.4.1`

#### Scenario: Scratch
- GIVEN образ `scratch`
- WHEN выполняется `docker run --rm image --version`
- THEN печатается `yamllint <version>`
- AND в образе нет shell, libc или Python

### Requirement: Документация

Проект ДОЛЖЕН (MUST) содержать:

- `README.md` с быстрым стартом и отличиями от yamllint;
- `docs/compatibility.md` с матрицей правил/опций и версией эталона;
- `DIVERGENCES.md` с осознанными расхождениями;
- `docs/migration.md` с инструкцией замены Python yamllint;
- ADR по ключевым архитектурным решениям.

#### Scenario: Пользователь проверяет совместимость
- GIVEN пользователь хочет заменить yamllint
- WHEN он открывает `docs/compatibility.md`
- THEN он видит статус каждого правила и опции
- AND понимает, какие расхождения ожидать

### Requirement: Процесс обновления upstream

При выходе новой версии yamllint ДОЛЖЕН (MUST) существовать автоматизированный процесс:

1. обновить pinned-версию;
2. запустить replay;
3. собрать список расхождений;
4. исправить или задокументировать;
5. обновить заявленную версию совместимости.

#### Scenario: Новая версия upstream
- GIVEN вышла yamllint 1.39.0
- WHEN запускается update-job
- THEN создаётся отчёт о расхождениях
- AND проект не заявляет совместимость с 1.39.0 до устранения расхождений
