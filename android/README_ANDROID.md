# RustCode для Android

Программа собирается из тех же исходников, что и версия для ПК (`src/lib.rs` — общий код,
`android_main` — точка входа Android, NativeActivity). Сборка через `cargo-apk`.

> Сборка - протестирована, проверена и готова к работе, но, в ней ещё есть довольно много багов и ошибок, которые требует времени на устранение.

> Если у вас возникли проблемы с портированием на телефоны, то читайте документацю Google

## Что нужно

- Rust (stable) и `rustup`.
- JDK 17 (нужен `keytool`).
- Android SDK: платформа **android-34** и build-tools (через Android Studio или `sdkmanager`).
- Android NDK (r26 или новее).
- Переменные окружения: `ANDROID_HOME` (папка SDK) и `ANDROID_NDK_ROOT` (папка NDK).

Если сайты Google недоступны, SDK и NDK придётся скачать через другой канал.
Вариант без установки: запустить сборку на GitHub (`.github/workflows/android.yml`),
там SDK и NDK уже есть.

## Сборка

Linux / macOS:

    ./android/build-android.sh
    ./android/build-android.sh

Windows:

    android\build-android.bat

Результат: `target/release/apk/RustCode.apk`. Установка на телефон (включите отладку по USB):

    adb install -r target/release/apk/RustCode.apk

Для эмулятора добавьте цель `x86_64-linux-android` в `build_targets` в `Cargo.toml`
и выполните `rustup target add x86_64-linux-android`.

> Важно! Сейчас версия может быть забагованной, например, известные из них: не открывается браузер, сломанный шрифт, не оптимизированный интерфейс и другие. Будет исправленно с новыми апдейтами APK-версий
