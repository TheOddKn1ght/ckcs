#!/bin/bash
set -euo pipefail

if [[ $# -gt 1 ]]; then
    printf 'Usage: %s [output-directory]\n' "$0" >&2
    exit 2
fi

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
output="${1:-"$root/dist"}"
mkdir -p "$output"
output="$(cd "$output" && pwd)"
cd "$root"

app="$output/CKCS.app"
lock="$output/.ckcs-packaging"
if ! mkdir "$lock"; then
    printf 'Could not reserve the packaging directory at %s.\n' "$lock" >&2
    exit 1
fi
stage="$lock/CKCS.app"
backup="$lock/previous.app"
cleanup() {
    if [[ -d "$backup" && ! -e "$app" ]]; then
        if ! mv "$backup" "$app"; then
            printf 'The previous build is at %s.\n' "$backup" >&2
            return
        fi
    fi
    rm -rf "$lock"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

if [[ -L "$app" || ( -e "$app" && ! -d "$app" ) ]]; then
    printf 'Expected an app directory at %s.\n' "$app" >&2
    exit 1
fi

mkdir -p "$stage/Contents/MacOS" "$stage/Contents/Resources"
cp Resources/Info.plist "$stage/Contents/Info.plist"
plutil -lint "$stage/Contents/Info.plist"
cp Resources/{icon.icns,CREDITS.md,KBSIM-LICENSE.txt,SONY-KEYBOARD-DATASET-LICENSE.txt,provenance.json} \
    "$stage/Contents/Resources/"
cp -R Resources/sounds "$stage/Contents/Resources/"

binaries=()
for architecture in arm64 x86_64; do
    triple="$architecture-apple-macosx13.0"
    build_args=(--configuration release --triple "$triple" --scratch-path ".build/package-$architecture")
    swift build "${build_args[@]}" --product ckcs
    bin_dir="$(swift build "${build_args[@]}" --show-bin-path)"
    binaries+=("$bin_dir/ckcs")
done

executable="$stage/Contents/MacOS/ckcs"
lipo -create "${binaries[@]}" -output "$executable"
lipo "$executable" -verify_arch arm64
lipo "$executable" -verify_arch x86_64
chmod 755 "$executable"

identity="${CKCS_SIGNING_IDENTITY:--}"
if [[ "$identity" == "-" ]]; then
    codesign --force --sign - --timestamp=none "$stage"
else
    codesign --force --sign "$identity" --options runtime --timestamp "$stage"
fi
codesign --verify --deep --strict "$stage"

if [[ -d "$app" ]]; then
    mv "$app" "$backup"
fi
mv "$stage" "$app"
printf 'Built %s\n' "$app"
