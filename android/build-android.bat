@echo off
rem Сборка APK для Android (Windows)
rem Запуск: android\build_android.bat [release|debug]
rem Результат: target\release\apk\RustCode.apk

setlocal
chcp 65001 > nul

set "MODE=%~1"
if "%MODE%"=="" set "MODE=release"

cd /d "%~dp0\.."

if "%ANDROID_HOME%"=="" set "ANDROID_HOME=%ANDROID_SDK_ROOT%"
if "%ANDROID_HOME%"=="" (
    echo Не задана переменная ANDROID_HOME ^(папка Android SDK^)
    exit /b 1
)

if "%ANDROID_NDK_ROOT%"=="" set "ANDROID_NDK_ROOT=%ANDROID_NDK_HOME%"
if "%ANDROID_NDK_ROOT%"=="" (
    echo Не задана переменная ANDROID_NDK_ROOT ^(папка Android NDK^)
    exit /b 1
)

if not exist "android\debug.keystore" (
    echo Создание android\debug.keystore...
    keytool -genkeypair -v -keystore "android\debug.keystore" ^
        -storepass android -keypass android -alias androiddebugkey ^
        -keyalg RSA -keysize 2048 -validity 10000 ^
        -dname "CN=Android Debug,O=Android,C=US" || goto :error
)

where keytool > nul 2>&1 || (
    echo Не найден keytool — установите JDK 17
    exit /b 1
)

rem cargo-apk раскрывает $HOME в настройках подписи
if "%HOME%"=="" set "HOME=%USERPROFILE%"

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
echo Готово: target\%MODE%\apk\RustCode.apk
echo Установка на телефон по USB: adb install -r target\%MODE%\apk\RustCode.apk

endlocal
