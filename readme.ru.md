# RustCode
![GitHub Release](https://img.shields.io/github/v/release/K1sh-M1sh-Studio/RustCode)
![GitHub Actions Workflow Status](https://img.shields.io/github/actions/workflow/status/K1sh-M1sh-Studio/RustCode/build.yml)
![GitHub Issues by label](https://img.shields.io/github/issues/K1sh-M1sh-Studio/RustCode/bug)
![GitHub Downloads (all assets, all releases)](https://img.shields.io/github/downloads/K1sh-M1sh-Studio/RustCode/total)
![Rust](https://img.shields.io/badge/Language-Rust-green)

<img src="images/BannerGitHub.png">

**RustCode** - легковесная IDE, сделана на Rust с egui. Сделана для повседневных задач.

С помощью Rust, скорость верстки равна скриптам на C++ и C.
Легкая сборка: встроенный менеджер пакетов и сборок ``cargo`` упращает управление зависимости и проектами.
Безопасность памяти: память контролируется через правила владения, заимствования и времени жизни еще на этапе компиляции. Это защищает от ошибок с памятью и гонок данных без замедления работы программы.

---

## В чём плюсы RustCode:
1. Git - Add, Commit, Push - всё то, чтобы не потерять проект
2. Workflows - компиляция под три системы сразу: Linux, Windows и Android (можете добавить поддержку MacOS)
3. Поддержка четырёх языков программирования: C++, Python, GO, Rust
4. Поддержка двух языков: Английский и Русский
5. Удобный интерфейс - не нужно привыкать к новому и не надо учиться, чтобы просто начать программировать
6. Терминал - можете сразу запустить вашу команду без запуска PowerShell
7. Удобный запуск: укажите в настройках команду запуска и компиляции и запускайте в редакторе
8. Автосохранение - сохраняйтесь, чтобы не потерять свой прогресс
9. Свободная лицензия - редактируйте, продавайте и делайте всё то, что хотите с этим проектом без бумаг
10. Много тем под ваше настроение и настрою к программированию

**Для разработчиков своего ПО:**
1. Скачайте этот исходник через GitHub: ``git clone https://github.com/K1sh-M1sh-Studio/RustCode .``
2. Изменяйте файлы через ваш IDE
3. Компиляция: ``cargo build --release`` или файл build.bat || Запуск (Для проверки скрипта): ``cargo run``
4. *Обязательно* редактируйте .gitignore, чтобы важные данные и токены не ушли в Git

---

## Как скачать:
1. Через [GitHub Releases](https://github.com/K1sh-M1sh-Studio/RustCode/releases): чтобы самому не компилировать программу, не скачивать Rust и другие зависимости, скачайте .exe-файл программы и готово! Вы готовы к созданию!
2. Через самостоятельную компиляцию программы: если вы не хотите скачивать .exe-файл с [GitHub Releases](https://github.com/K1sh-M1sh-Studio/RustCode/releases), то вы можете скачать исходники программы и самому скомпилировать программу на своём ПК

---

## Системные требования:
Для пользователя:

    Процессор: 1.2 ГГц
    ОЗУ: 1 GB
    Диск: 1 GB

 Для создателей своего ПО:

     Процессор: 1.6 ГГц
     ОЗУ: 8 GB
     Диск: 500 МБ (с папкой target - 10 GB)

[English](readme.md) | **Русский**

---

## Документация:
1. [Скачивание программы и начало работы](Documentation/first_step.md)
2. [Git и его настройка](Documentation/git.md)
3. [Комманды для запуска](Documentation/command_to_start.md)
4. [Доверие к папке и к его подпапкам](Documentation/trust.md)

## Документация для разработчиков:
1. [Сборка RustCode из исходного кода](Documentation/ForDevelopers/first_step.md)
2. [Архитектура проекта и его файлы](Documentation/ForDevelopers/ProjectArchitecture)
3. [Языки и локализация программы](Documentation/ForDevelopers/lang.md)
4. [Компиляция проекта](Documentation/ForDevelopers/build.md)

<img src="images/BannerDownload.png">

[**Скачивайте с GitHub Releases!**](https://github.com/K1sh-M1sh-Studio/RustCode/releases)

## Удачного кодинга!

<img src="images/Banner.png">

**Разработанно и спроектированно**: K1sh-M1sh - help.k1shm1sh@gmail.com (@k1shm1sh25, [Twitter](https://x.com/K1shM1sh122))

---
License: [**MIT**](LICENSE)