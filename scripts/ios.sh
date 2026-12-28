#!/bin/bash
# Makes an iOS app of a program, and starts it in the simulator.
#
#   scripts/ios.sh run   -p todos                       builds, installs and starts it
#   scripts/ios.sh run   -p todos --bin todos-gallery   its gallery
#   scripts/ios.sh build -p kits --release              only the app, whose path is printed last
#
#   --title "My app"   the name under the icon; --id com.example.app   what iOS knows it by
#   --on "iPad Air"    the simulator to start it in, by name or UDID; the one that runs, or a new iPhone, if not said
#   --target aarch64-apple-ios   for an iPhone, only with `build`: the app is not signed, which an iPhone asks for
#
# The program needs one that starts it: see `earkeep_framework::ios_main!`. It takes Xcode with a simulator of iOS. There
# is no Xcode project.
set -euo pipefail
cd "$(dirname "$0")/.."

fail() { echo "$1" >&2; exit 1; }

what=${1:-}; shift || true
[[ $what == run || $what == build ]] || fail "It is: scripts/ios.sh run|build -p package [--bin program] [--release]"
package='' program='' title='' id='' on='' target=aarch64-apple-ios-sim profile=debug
while (($#)); do
    case $1 in
        -p | --package) package=$2; shift ;;
        --bin) program=$2; shift ;;
        --title) title=$2; shift ;;
        --id) id=$2; shift ;;
        --on) on=$2; shift ;;
        --target) target=$2; shift ;;
        --release) profile=release ;;
        *) fail "$1 is not known" ;;
    esac
    shift
done
[[ $package ]] || fail "-p says which package"
program=${program:-$package}
id=${id:-com.earkeep.examples.$program}
title=${title:-$program}
case $target in
    aarch64-apple-ios-sim | x86_64-apple-ios) sdk=iphonesimulator platform=iPhoneSimulator ;;
    aarch64-apple-ios) sdk=iphoneos platform=iPhoneOS ;;
    *) fail "$target is not one of aarch64-apple-ios-sim, x86_64-apple-ios and aarch64-apple-ios" ;;
esac
[[ $what == build || $sdk == iphonesimulator ]] || fail "An iPhone needs a signed app: \`build\` it, and sign it with Xcode's tools"

# The command line tools alone have no iOS. Xcode is used where it is, also if it was not chosen with xcode-select.
if [[ -z ${DEVELOPER_DIR:-} ]] && ! xcrun --sdk "$sdk" --show-sdk-path >/dev/null 2>&1; then
    export DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer
fi
xcrun --sdk "$sdk" --show-sdk-path >/dev/null || fail "Xcode is missing, or was not opened yet: see docs/ios.md"

least=16.0
export IPHONEOS_DEPLOYMENT_TARGET=$least
flags=()
[[ $profile == release ]] && flags=(--release)
cargo build -p "$package" --example "$program-ios" --target "$target" ${flags[@]+"${flags[@]}"}

out=${CARGO_TARGET_DIR:-target}/ios/$sdk-$profile
app=$out/$program.app
rm -rf "$app"
mkdir -p "$app"
cp "${CARGO_TARGET_DIR:-target}/$target/$profile/examples/$program-ios" "$app/$program"

escape() { printf '%s' "$1" | sed -e 's/&/\&amp;/g' -e 's/</\&lt;/g' -e 's/[\\&|]/\\&/g'; }
sed -e "s|@ID@|$id|" -e "s|@PROGRAM@|$program|" -e "s|@TITLE@|$(escape "$title")|" -e "s|@LEAST@|$least|" \
    -e "s|@PLATFORM@|$platform|" scripts/ios/Info.plist > "$app/Info.plist"
plutil -lint -s "$app/Info.plist"
[[ $sdk == iphonesimulator ]] && codesign --force --sign - --timestamp=none "$app"

if [[ $what == run ]]; then
    # Lines are: `    iPhone 17 Pro (UDID) (Booted)`. The newest iOS is listed last.
    all=$(xcrun simctl list devices available | grep -E '\([0-9A-F-]{36}\)' || true)
    if [[ $on ]]; then
        line=$(grep -F "$on" <<< "$all" | tail -1 || true)
    else
        line=$(grep -F '(Booted)' <<< "$all" | tail -1 || true)
        [[ $line ]] || line=$(grep -F 'iPhone' <<< "$all" | tail -1 || true)
    fi
    [[ $line ]] || fail "There is no such simulator: see \`xcrun simctl list\`, and \`xcodebuild -downloadPlatform iOS\`"
    device=$(grep -oE '[0-9A-F-]{36}' <<< "$line" | head -1)
    xcrun simctl bootstatus "$device" -b >&2
    # What shows the simulator is another app since Xcode 27.
    open -a DeviceHub 2>/dev/null || open -a Simulator || true
    xcrun simctl install "$device" "$app"
    xcrun simctl launch --terminate-running-process "$device" "$id" >&2
    echo "What it prints: xcrun simctl launch --console-pty --terminate-running-process $device $id" >&2
fi
echo "$app"
