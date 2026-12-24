#!/bin/bash
# Makes an Android app of a program, and starts it on the phone or emulator that is connected.
#
#   scripts/android.sh run   -p todos                       builds, installs and starts it
#   scripts/android.sh run   -p todos --bin todos-gallery   its gallery
#   scripts/android.sh build -p kits --release              only the APK, whose path is printed last
#
#   --title "My app"   the name under the icon; --id com.example.app   what Android knows it by
#   --target x86_64-linux-android   for an emulator on a PC; aarch64-linux-android if not said
#
# The program needs a library that starts it: see `earkeep_framework::android_main!`. It takes the Android SDK with a platform, build-tools and
# an NDK in ANDROID_HOME, and a JDK in JAVA_HOME. There is no Gradle. The APK is signed with a key for debugging, which
# is made if there is none.
set -euo pipefail
cd "$(dirname "$0")/.."

fail() { echo "$1" >&2; exit 1; }
newest() { ls -d "$1"/* 2>/dev/null | sort -V | tail -1; }

what=${1:-}; shift || true
[[ $what == run || $what == build ]] || fail "It is: scripts/android.sh run|build -p package [--bin program] [--release]"
package='' program='' title='' id='' target=aarch64-linux-android profile=debug
while (($#)); do
    case $1 in
        -p | --package) package=$2; shift ;;
        --bin) program=$2; shift ;;
        --title) title=$2; shift ;;
        --id) id=$2; shift ;;
        --target) target=$2; shift ;;
        --release) profile=release ;;
        *) fail "$1 is not known" ;;
    esac
    shift
done
[[ $package ]] || fail "-p says which package"
program=${program:-$package}
library=${program//-/_}
id=${id:-com.earkeep.examples.$library}
title=${title:-$program}
case $target in
    aarch64-linux-android) abi=arm64-v8a ;;
    x86_64-linux-android) abi=x86_64 ;;
    *) fail "$target is not one of aarch64-linux-android and x86_64-linux-android" ;;
esac

[[ -d ${ANDROID_HOME:-} ]] || fail "ANDROID_HOME has to be the folder of the Android SDK"
[[ -x ${JAVA_HOME:-}/bin/javac ]] || fail "JAVA_HOME has to be the folder of a JDK"
export PATH=$JAVA_HOME/bin:$PATH
ndk=${ANDROID_NDK_HOME:-$(newest "$ANDROID_HOME/ndk")}
tools=$(newest "$ANDROID_HOME/build-tools")
platform=$(newest "$ANDROID_HOME/platforms")/android.jar
[[ -d $ndk && -d $tools && -f $platform ]] || fail "The SDK needs a platform, build-tools and an NDK: see sdkmanager"

# The oldest Android that EarkeepActivity.java runs on is 11.
least=30
clang=$(echo "$ndk"/toolchains/llvm/prebuilt/*/bin)
linker=$clang/$target$least-clang
variable=$(echo "$target" | tr 'a-z-' 'A-Z_')
# Android 15 and later may have pages of 16 KB.
export "CARGO_TARGET_${variable}_RUSTFLAGS=-C link-arg=-Wl,-z,max-page-size=16384"
export "CARGO_TARGET_${variable}_LINKER=$linker" "CC_${target//-/_}=$linker" "AR_${target//-/_}=$clang/llvm-ar"

out=${CARGO_TARGET_DIR:-target}/android/$program-$profile
rm -rf "$out"
mkdir -p "$out"/{classes,dex,res,apk/lib/$abi}

flags=()
[[ $profile == release ]] && flags=(--release)
cargo build -p "$package" --example "$program-android" --target "$target" ${flags[@]+"${flags[@]}"}
"$clang/llvm-strip" --strip-debug -o "$out/apk/lib/$abi/lib$library.so" \
    "${CARGO_TARGET_DIR:-target}/$target/$profile/examples/lib${library}_android.so"

javac -nowarn -source 11 -target 11 -cp "$platform" -d "$out/classes" \
    crates/earkeep-framework-shell/android/EarkeepActivity.java 2>&1 | grep -v '^warning\|^[0-9]* warning' >&2 || true
[[ -f $out/classes/com/earkeep/framework/EarkeepActivity.class ]] || fail "EarkeepActivity.java does not compile"
"$tools/d8" --min-api $least --lib "$platform" --output "$out/apk" "$out"/classes/com/earkeep/framework/*.class

escape() { printf '%s' "$1" | sed -e 's/&/\&amp;/g' -e 's/</\&lt;/g' -e 's/"/\&quot;/g' -e 's/[\\&|]/\\&/g'; }
sed -e "s|@ID@|$id|" -e "s|@LIBRARY@|$library|" -e "s|@TITLE@|$(escape "$title")|" \
    scripts/android/AndroidManifest.xml > "$out/AndroidManifest.xml"
"$tools/aapt2" compile --dir scripts/android/res -o "$out/res.zip"
debuggable=()
[[ $profile == debug ]] && debuggable=(--debug-mode)
"$tools/aapt2" link -I "$platform" --manifest "$out/AndroidManifest.xml" --min-sdk-version $least \
    --target-sdk-version 36 --version-code 1 --version-name 0.1.0 ${debuggable[@]+"${debuggable[@]}"} \
    -o "$out/plain.apk" "$out/res.zip"
# Not compressed, so that Android maps the library from the APK.
(cd "$out/apk" && zip -q -0 -r ../plain.apk .)
"$tools/zipalign" -f -P 16 4 "$out/plain.apk" "$out/aligned.apk"

key=${ANDROID_USER_HOME:-$HOME/.android}/debug.keystore
if [[ ! -f $key ]]; then
    mkdir -p "$(dirname "$key")"
    keytool -genkeypair -keystore "$key" -storepass android -keypass android -alias androiddebugkey \
        -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Android Debug,O=Android,C=US" 2>/dev/null
fi
apk=$out/$program.apk
"$tools/apksigner" sign --ks "$key" --ks-pass pass:android --key-pass pass:android --out "$apk" "$out/aligned.apk"

if [[ $what == run ]]; then
    adb=$ANDROID_HOME/platform-tools/adb
    "$adb" install -r "$apk" >&2
    "$adb" shell am start -n "$id/com.earkeep.framework.EarkeepActivity" >&2
    echo "Its log: $adb logcat -s RustStdoutStderr" >&2
fi
echo "$apk"
