#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
export JAVA_HOME="${JAVA_HOME:-/opt/homebrew/opt/openjdk/libexec/openjdk.jdk/Contents/Home}"
export PATH="$JAVA_HOME/bin:$PATH"
SDK="${ANDROID_SDK_ROOT:-$PWD/.toolchain/sdk}"
TOOLS="$SDK/build-tools/35.0.0"
PLATFORM="$SDK/platforms/android-36/android.jar"
mkdir -p build/test/classes build/test/dex
javac --release 8 -classpath "$PLATFORM:build/classes" -d build/test/classes test/DeviceCheck.java
"$TOOLS/aapt2" link -o build/test/resources.apk -I "$PLATFORM" --manifest test/AndroidManifest.xml
find build/test/classes -name '*.class' > build/test/classes.txt
"$TOOLS/d8" --min-api 26 --lib "$PLATFORM" --classpath build/classes --output build/test/dex @build/test/classes.txt
cp build/test/resources.apk build/test/unsigned.apk
(cd build/test/dex && zip -q ../unsigned.apk classes*.dex)
"$TOOLS/zipalign" -f 4 build/test/unsigned.apk build/test/aligned.apk
"$TOOLS/apksigner" sign --ks "${LOCALSITES_KEYSTORE:-.signing/release.p12}" --ks-pass "file:${LOCALSITES_PASSWORD_FILE:-.signing/password}" --out build/test/device-check.apk build/test/aligned.apk
javac --release 8 -d build/test/url-check src/ch/plan44/localsites/SiteUrl.java test/SiteUrlCheck.java
java -cp build/test/url-check ch.plan44.localsites.SiteUrlCheck
