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
