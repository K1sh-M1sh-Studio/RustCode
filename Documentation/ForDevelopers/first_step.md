# Building RustCode from source code

## 1. General requirements (for all OS)
* **Git** - for cloning the repository.
* **Rust and Cargo** - the latest stable toolchain (installed via [rustup.rs](https://rustup.rs)).

---

## 2. Building for Windows
1. Install **Microsoft C++ Build Tools** (via Visual Studio Installer, select the *“C++ Desktop Development”* workload with the Windows SDK package). This is necessary for linking the application and embedding an icon via `winresource`.
2. Clone the repository and run the build in the project root:
   ```bash
   cargo build --release
   ```
   *(Alternatively, use the ready-made `build.bat` script.)*

---

## 3. Build for Linux
For the interface (`eframe`/`egui`), system dialogs (`rfd`), and the clipboard (`arboard`) to work, system development libraries are required:

* **Ubuntu / Debian:**
  ```bash
  sudo apt update
  sudo apt install -y build-essential pkg-config libgtk-3-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libfontconfig1-dev libssl-dev
  ```
* **Arch Linux:**
  ```bash
  sudo pacman -S --needed base-devel pkgconf gtk3 libxkbcommon fontconfig openssl
  ```

After installing the packages, run the following command in the project root:
```bash
cargo build --release
```
*(Or run `./build.sh`.)*

---

## 4. Building for Android (`.apk`)
The project uses the `[package.metadata.android]` configuration for the target platform Android 8.0+ (API 26–34).

1. **Install JDK 17** (required for `keytool` to work when signing APKs).
2. **Install the Android SDK** (including `platform-tools`, `build-tools`, and the **Android 14 / API 34** platform) and the **Android NDK**.
3. **Set the environment variables** in your system:
   * `ANDROID_HOME` — the path to the Android SDK folder.
   * `ANDROID_NDK_ROOT` — the path to the Android NDK folder.
   * `JAVA_HOME` — the path to the installed JDK 17.
4. **Install the Rust target architecture and the `cargo-apk` utility:**
   ```bash
   rustup target add aarch64-linux-android
   cargo install cargo-apk
   ```
5. **Build the APK:**

* **Windows:** run `android\build-android.bat`
 * **Linux:** run `./android/build-android.sh`
* **Manually (from the project root):** `cargo apk build --release`

*(Note: to sign the release, the `Cargo.toml` file specifies the `android/debug.keystore` file with the password `android`. If necessary, generate it via `keytool` or use scripts from the `android/` folder.)*