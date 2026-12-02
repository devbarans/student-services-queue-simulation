#!/bin/bash
set -euo pipefail

fail() {
    printf '%s\n' "$1" >&2
    exit 1
}

project_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)"
export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"

developer_dir="${DEVELOPER_DIR:-$(xcode-select -p 2>/dev/null || true)}"
if [[ "$developer_dir" == *.app ]]; then
    developer_dir="$developer_dir/Contents/Developer"
fi
simulator_app="$developer_dir/Applications/Simulator.app"
[[ -d "$simulator_app" ]] || fail "Xcode ve Simulator gerekli. Xcode’u bir kez açıp ilk kurulumu tamamla."
command -v cargo >/dev/null && command -v rustup >/dev/null ||
    fail "Rust ve rustup gerekli. Rust’u rustup ile kurduktan sonra yeniden çalıştır."

# Use the native simulator architecture even when Terminal is running under Rosetta.
architecture="$(uname -m)"
if [[ "$architecture" == x86_64 && "$(sysctl -n hw.optional.arm64 2>/dev/null || true)" == 1 ]]; then
    architecture=arm64
fi
case "$architecture" in
    arm64) rust_target=aarch64-apple-ios-sim ;;
    x86_64) rust_target=x86_64-apple-ios ;;
    *) fail "Desteklenmeyen Mac mimarisi: $architecture" ;;
esac

# Prefer an already booted phone, then the newest compatible installed runtime.
device="$(
    xcrun simctl list devices available -j | /usr/bin/osascript -l JavaScript -e '
        ObjC.import("Foundation");

        function run(args) {
            const input = $.NSFileHandle.fileHandleWithStandardInput.readDataToEndOfFile;
            const {devices} = JSON.parse(ObjC.unwrap($.NSString.alloc.initWithDataEncoding(input, $.NSUTF8StringEncoding)));
            const prefix = "com.apple.CoreSimulator.SimRuntime.iOS-";
            const candidates = [];
            for (const runtime of Object.keys(devices)) {
                if (!runtime.startsWith(prefix)) continue;
                const [major, minor = 0, patch = 0] = runtime.slice(prefix.length).split("-").map(Number);
                if (major < 17) continue;
                for (const entry of devices[runtime]) {
                    const model = entry.deviceTypeIdentifier || entry.name;
                    if (!/^(com\.apple\.CoreSimulator\.SimDeviceType\.)?iPhone[ -]/i.test(model)) continue;
                    candidates.push({
                        entry,
                        priority: (entry.state === "Booted" ? 1e9 : 0) + major * 1e6 + minor * 1e3 + patch
                    });
                }
            }
            candidates.sort((left, right) => right.priority - left.priority);
            const match = args[0] ? candidates.find(item => item.entry.udid === args[0]) : candidates[0];
            return match ? match.entry.udid : "";
        }
    ' "${QUEUE_DEMO_SIMULATOR_UDID:-}"
)" || fail "Simulator cihazları okunamadı. Xcode’da Simulator’ı açıp yeniden dene."

[[ -n "$device" ]] ||
    fail "Uygun Simulator bulunamadı. Xcode ayarlarından iOS 17 veya üstü bir iPhone Simulator ekle."

if ! rustup target list --installed | /usr/bin/grep -Fxq "$rust_target"; then
    printf 'İlk kurulum için Rust Simulator hedefi yükleniyor.\n'
    rustup target add "$rust_target"
fi

# Keep build products off Desktop and isolate checkouts with a path-derived key.
cache_key="$(printf '%s' "$project_root" | /usr/bin/shasum -a 256)"
cache_root="${TMPDIR:-/tmp}"
derived_data="${cache_root%/}/student-queue-simulator-${cache_key:0:16}"

printf 'Simulator hazırlanıyor.\n'
xcrun simctl bootstatus "$device" -b

printf 'Uygulama ve Rust motoru derleniyor.\n'
xcodebuild -quiet \
    -project "$project_root/ios/QueueDemo.xcodeproj" \
    -scheme QueueDemo -configuration Debug \
    -destination "platform=iOS Simulator,id=$device" \
    -derivedDataPath "$derived_data" build

app="$derived_data/Build/Products/Debug-iphonesimulator/QueueDemo.app"
bundle_id="$(/usr/libexec/PlistBuddy -c 'Print CFBundleIdentifier' "$app/Info.plist")"
xcrun simctl install "$device" "$app"
xcrun simctl launch --terminate-running-process "$device" "$bundle_id"
open -a "$simulator_app" --args -CurrentDeviceUDID "$device"
printf 'Öğrenci İşleri uygulaması Simulator’da açıldı.\n'
