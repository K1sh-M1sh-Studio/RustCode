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
