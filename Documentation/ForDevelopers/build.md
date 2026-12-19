# 4. Project compilation
### Explanation of how .bat files work:
**build.bat**:
```bash
@echo off
echo =======================================
echo   Building RustCode
echo =======================================
set /p mode="Enter mode (release/debug) [release]: "

if /I "%mode%"=="debug" (
    echo Running debug build...
    cargo build
) else (
    echo Running release build...
    cargo build --release
)

echo.
echo Build finished successfully!
pause
```

It is needed to compile the project for Windows. Here you can also choose whether to compile for the release version or for debug.
It will automatically start the build and begin the compilation.

---

**build.sh**:
```sh
#!/bin/bash

set -e

echo "======================================="
echo "  Building RustCode"
echo "======================================="

read -p "Enter mode (release/debug) [release]: " mode

if [[ "${mode,,}" == "debug" ]]; then
    echo "Running debug build..."
    cargo build
else
    echo "Running release build..."
    cargo build --release
fi

echo ""
echo "Build finished successfully!"
read -p "Press Enter to exit..."
```
It is needed for compilation under Linux. Yes, they don’t change at all; the language just changes.

---

**build.bat in folder `android/`**:
```bash
@echo off
setlocal

rem Build APK for Android (Windows)
rem Usage: android\build-android.bat [release|debug]
rem Output: target\release\apk\RustCode.apk

set "MODE=%~1"
if "%MODE%"=="" set "MODE=release"

cd /d "%~dp0\.."

if not defined ANDROID_HOME set "ANDROID_HOME=%ANDROID_SDK_ROOT%"
if not defined ANDROID_HOME (
    echo Error: ANDROID_HOME is not set ^(Android SDK folder^)
    exit /b 1
)

if not defined ANDROID_NDK_ROOT set "ANDROID_NDK_ROOT=%ANDROID_NDK_HOME%"
if not defined ANDROID_NDK_ROOT (
    echo Error: ANDROID_NDK_ROOT is not set ^(Android NDK folder^)
    exit /b 1
)

where keytool > nul 2>&1 || (
    echo Error: keytool not found - install JDK 17 and add it to PATH
    exit /b 1
)

if not exist "android\debug.keystore" (
    echo Creating android\debug.keystore...
    keytool -genkeypair -v -keystore "android\debug.keystore" ^
        -storepass android -keypass android -alias androiddebugkey ^
        -keyalg RSA -keysize 2048 -validity 10000 ^
        -dname "CN=Android Debug,O=Android,C=US" || exit /b 1
)

if not defined HOME set "HOME=%USERPROFILE%"

rustup target add aarch64-linux-android || exit /b 1
where cargo-apk > nul 2>&1 || cargo install cargo-apk --locked || exit /b 1

if not exist "%HOME%\.android\debug.keystore" (
    if not exist "%HOME%\.android" mkdir "%HOME%\.android"
    keytool -genkeypair -v -keystore "%HOME%\.android\debug.keystore" ^
        -storepass android -keypass android -alias androiddebugkey ^
        -keyalg RSA -keysize 2048 -validity 10000 ^
        -dname "CN=Android Debug,O=Android,C=US" || exit /b 1
)

if /i "%MODE%"=="release" (
    cargo apk build --release --lib || exit /b 1
) else (
    cargo apk build --lib || exit /b 1
)

echo.
echo Done: target\%MODE%\apk\RustCode.apk
echo Install via USB: adb install -r target\%MODE%\apk\RustCode.apk

endlocal
```

It is needed to compile the project for Android. Here, it checks whether JDK 17 and NDK are available. ``adb install -r target\%MODE%\apk\RustCode.apk`` is needed to install it on a phone.

---

**build.sh in folder `android/`**:
```sh
set -euo pipefail

MODE="${1:-release}"
cd "$(dirname "$0")/.."

export ANDROID_HOME="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
if [ -z "${ANDROID_HOME}" ]; then
  echo "The ANDROID_HOME variable (Android SDK folder) is not set." >&2
  exit 1
fi
if [ -z "${ANDROID_NDK_ROOT:-}" ] && [ -z "${ANDROID_NDK_HOME:-}" ]; then
  echo "The ANDROID_NDK_ROOT variable (Android NDK folder) is not set." >&2
  exit 1
fi
command -v keytool >/dev/null 2>&1 || { echo "keytool not found: install JDK 17." >&2; exit 1; }

rustup target add aarch64-linux-android

command -v cargo-apk >/dev/null 2>&1 || cargo install cargo-apk --locked

KEYSTORE="$HOME/.android/debug.keystore"
if [ ! -f "$KEYSTORE" ]; then
  mkdir -p "$HOME/.android"
  keytool -genkeypair -v -keystore "$KEYSTORE" -storepass android -keypass android \
    -alias androiddebugkey -keyalg RSA -keysize 2048 -validity 10000 \
    -dname "CN=Android Debug,O=Android,C=US"
fi

if [ "$MODE" = "release" ]; then
  cargo apk build --release --lib
else
  cargo apk build --lib
fi

echo
echo "Done: target/${MODE}/apk/RustCode.apk"
echo "Installation on the phone via USB: adb install -r target/${MODE}/apk/RustCode.apk"
```

Yes, the principle of compilation and verification doesn’t change; it’s just the language that changes.