# RustCode for Android

The program is built from the same source code as the PC version (`src/lib.rs` — common code,
`android_main` — Android entry point, NativeActivity). Build via `cargo-apk`.

> The build has been tested, verified, and is ready for use, but it still contains quite a few bugs and errors that will require time to fix.

> If you encounter problems with porting to phones, read the Google documentation.

## What you need

- Rust (stable) and `rustup`.
- JDK 17 (you need `keytool`).
- Android SDK: platform **android-34** and build-tools (via Android Studio or `sdkmanager`).
- Android NDK (r26 or newer).
- Environment variables: `ANDROID_HOME` (SDK folder) and `ANDROID_NDK_ROOT` (NDK folder).

If Google sites are unavailable, you will have to download the SDK and NDK via another channel.
Option without installation: run the build on GitHub (`.github/workflows/android.yml`),
the SDK and NDK are already available there.

## Build

Linux / macOS:

    ./android/build-android.sh
    ./android/build-android.sh

Windows:

    android\build-android.bat

Result: `target/release/apk/RustCode.apk`. Installation on a phone (enable USB debugging):

    adb install -r target/release/apk/RustCode.apk

For the emulator, add the target `x86_64-linux-android` to `build_targets` in `Cargo.toml`
and run `rustup target add x86_64-linux-android`.

> Important! Currently, the version may be buggy, for example, well-known ones: the browser does not open, the font is broken, the interface is not optimized, and others. It will be fixed with new APK version updates.

## Phone interface

- If the window width is less than 600 points, compact mode is enabled: the entire menu is under the "Menu"
button, the sidebar button is in the toolbar, the sidebar opens to the full screen
and closes after opening the file, only the main thing remains in the status bar.
- If the shorter side of the screen is less than 320 pixels, a warning “Screen is small” is displayed at the top.
  The thresholds are set in `src/platform.rs` (`COMPACT_MAX_WIDTH`, `SMALL_SCREEN_MIN_SIDE`).