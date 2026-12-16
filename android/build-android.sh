#!/usr/bin/env bash
# Сборка APK для Android.
# Запуск из любой папки:  ./android/build-android.sh [release|debug]
# Результат: target/<release|debug>/apk/RustCode.apk
set -euo pipefail

MODE="${1:-release}"
cd "$(dirname "$0")/.."

# 1. Android SDK и NDK должны быть установлены (см. android/README_ANDROID.md)
export ANDROID_HOME="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
if [ -z "${ANDROID_HOME}" ]; then
  echo "Не задана переменная ANDROID_HOME (папка Android SDK)." >&2
  exit 1
fi
if [ -z "${ANDROID_NDK_ROOT:-}" ] && [ -z "${ANDROID_NDK_HOME:-}" ]; then
  echo "Не задана переменная ANDROID_NDK_ROOT (папка Android NDK)." >&2
  exit 1
fi
command -v keytool >/dev/null 2>&1 || { echo "Не найден keytool: установите JDK 17." >&2; exit 1; }

# 2. Цель Rust для 64-битных телефонов (для эмулятора добавьте x86_64-linux-android)
rustup target add aarch64-linux-android

# 3. Инструмент сборки APK
command -v cargo-apk >/dev/null 2>&1 || cargo install cargo-apk --locked

# 4. Ключ подписи: release-сборка подписывается отладочным ключом
KEYSTORE="$HOME/.android/debug.keystore"
if [ ! -f "$KEYSTORE" ]; then
  mkdir -p "$HOME/.android"
  keytool -genkeypair -v -keystore "$KEYSTORE" -storepass android -keypass android \
    -alias androiddebugkey -keyalg RSA -keysize 2048 -validity 10000 \
    -dname "CN=Android Debug,O=Android,C=US"
fi

# 5. Сборка
if [ "$MODE" = "release" ]; then
  cargo apk build --release --lib
else
  cargo apk build --lib
fi

echo
echo "Готово: target/${MODE}/apk/RustCode.apk"
echo "Установка на телефон по USB:  adb install -r target/${MODE}/apk/RustCode.apk"
