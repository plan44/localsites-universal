#!/bin/sh
# No Gradle, NDK, third-party Android libraries or architecture-specific binaries.
set -eu
cd "$(dirname "$0")"
export JAVA_HOME="${JAVA_HOME:-/opt/homebrew/opt/openjdk/libexec/openjdk.jdk/Contents/Home}"
export PATH="$JAVA_HOME/bin:$PATH"
SDK="${ANDROID_SDK_ROOT:-$PWD/.toolchain/sdk}"
TOOLS="$SDK/build-tools/35.0.0"
PLATFORM="$SDK/platforms/android-36/android.jar"
for tool in "$TOOLS/aapt2" "$TOOLS/d8" "$TOOLS/zipalign" "$TOOLS/apksigner"; do
    if [ ! -x "$tool" ]; then echo "Missing Android SDK build-tools 35.0.0: $tool" >&2; exit 1; fi
done
test -f "$PLATFORM" || { echo 'Install Android SDK platform 36.' >&2; exit 1; }
rm -rf build
mkdir -p build/classes build/dex res/drawable ../artifacts
cp ../assets/app-icon.png res/drawable/app_icon.png
"$TOOLS/aapt2" compile --dir res -o build/resources.zip
"$TOOLS/aapt2" link -o build/resources.apk -I "$PLATFORM" --manifest AndroidManifest.xml --java build --min-sdk-version 26 --target-sdk-version 35 build/resources.zip
find src build/ch -name '*.java' > build/sources.txt
javac --release 8 -encoding UTF-8 -classpath "$PLATFORM" -d build/classes @build/sources.txt
find build/classes -name '*.class' > build/classes.txt
"$TOOLS/d8" --release --min-api 26 --lib "$PLATFORM" --output build/dex @build/classes.txt
cp build/resources.apk build/unsigned.apk
(cd build/dex && zip -q ../unsigned.apk classes*.dex)
"$TOOLS/zipalign" -f -p 4 build/unsigned.apk build/aligned.apk
# Preserve this local release identity for future website APK upgrades.
# Publisher-supplied signing is also supported; passwords are never printed.
if [ -z "${LOCALSITES_KEYSTORE:-}" ]; then
    mkdir -p .signing
    chmod 700 .signing
    if [ ! -f .signing/release.p12 ]; then
        (umask 077; openssl rand -hex 24 > .signing/password)
        keytool -genkeypair -keystore .signing/release.p12 -storetype PKCS12 \
            -storepass:file .signing/password -alias localsites -keyalg RSA -keysize 3072 \
            -validity 10000 -dname 'CN=LocalSites Android' >/dev/null
        chmod 600 .signing/release.p12
    fi
    LOCALSITES_KEYSTORE="$PWD/.signing/release.p12"
    LOCALSITES_PASSWORD_FILE="$PWD/.signing/password"
fi
: "${LOCALSITES_PASSWORD_FILE:?Set LOCALSITES_PASSWORD_FILE with LOCALSITES_KEYSTORE}"
APK=../artifacts/LocalSites-0.1.0-android.apk
"$TOOLS/apksigner" sign --ks "$LOCALSITES_KEYSTORE" --ks-pass "file:$LOCALSITES_PASSWORD_FILE" --out "$APK" build/aligned.apk
"$TOOLS/apksigner" verify --verbose "$APK"
"$TOOLS/aapt2" dump badging "$APK" > build/apk-info.txt
(cd ../artifacts && shasum -a 256 LocalSites-0.1.0-android.apk > LocalSites-0.1.0-android.apk.sha256)
echo "Built $APK"
