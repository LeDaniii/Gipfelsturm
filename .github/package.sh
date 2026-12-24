#!/bin/bash
# Läuft auf macOS. Die vier Desktop-Builds liegen unter binaries/<Rust-Ziel>.
set -euo pipefail
version=$(awk -F '"' '/^version = /{print $2; exit}' Cargo.toml)
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]
prefix="Gipfelsturm-$version"
mkdir dist
for system in windows linux macos; do
  dir="$system/Gipfelsturm"
  mkdir -p "$dir"
  cp SPIELEN.txt QUELLEN.txt LIZENZEN-RUST.txt assets/Barlow-Lizenz.txt "$dir/"
done
cp binaries/x86_64-pc-windows-msvc/Gipfelsturm.exe windows/Gipfelsturm/
cp binaries/x86_64-unknown-linux-gnu/gipfelsturm linux/Gipfelsturm/
chmod 755 linux/Gipfelsturm/gipfelsturm
file windows/Gipfelsturm/Gipfelsturm.exe | grep 'PE32+'
file linux/Gipfelsturm/gipfelsturm | grep 'ELF 64-bit'
(cd windows && zip -q -r -3 "../dist/$prefix-windows-x86_64.zip" Gipfelsturm)
COPYFILE_DISABLE=1 tar -czf "dist/$prefix-linux-x86_64.tar.gz" -C linux Gipfelsturm

app=macos/Gipfelsturm/Gipfelsturm.app
bin="$app/Contents/MacOS/gipfelsturm"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
lipo -create binaries/{aarch64,x86_64}-apple-darwin/gipfelsturm -output "$bin"
chmod 755 "$bin"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleExecutable</key><string>gipfelsturm</string>
  <key>CFBundleName</key><string>Gipfelsturm</string>
  <key>CFBundleIdentifier</key><string>io.github.ledaniii.gipfelsturm</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleIconFile</key><string>Gipfelsturm.icns</string>
  <key>LSMinimumSystemVersion</key><string>12.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSPrincipalClass</key><string>NSApplication</string>
</dict></plist>
PLIST
plutil -lint "$app/Contents/Info.plist"
mkdir Gipfelsturm.iconset
swift .github/icon.swift
iconutil -c icns Gipfelsturm.iconset -o "$app/Contents/Resources/Gipfelsturm.icns"
codesign --force --sign - --timestamp=none "$app"
ditto -c -k --keepParent macos/Gipfelsturm "dist/$prefix-macos-universal.zip"

# Prüfe die tatsächlich ausgelieferten Dateien nach dem Entpacken.
mkdir -p check/{linux,macos,windows}
unzip -q "dist/$prefix-windows-x86_64.zip" -d check/windows
cmp windows/Gipfelsturm/Gipfelsturm.exe check/windows/Gipfelsturm/Gipfelsturm.exe
tar -xzf "dist/$prefix-linux-x86_64.tar.gz" -C check/linux
test -x check/linux/Gipfelsturm/gipfelsturm
cmp linux/Gipfelsturm/gipfelsturm check/linux/Gipfelsturm/gipfelsturm
ditto -x -k "dist/$prefix-macos-universal.zip" check/macos
codesign --verify --deep --strict --verbose=2 "check/$app"
test -x "check/$bin"
lipo "check/$bin" -verify_arch arm64 x86_64
lipo -info "check/$bin"
(cd dist && shasum -a 256 *.zip *.tar.gz > SHA256SUMS.txt && shasum -a 256 -c SHA256SUMS.txt)
echo "VERSION=$version" >> "$GITHUB_ENV"
