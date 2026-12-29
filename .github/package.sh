#!/bin/bash
# Läuft auf macOS. Die vier Desktop-Builds liegen unter binaries/<Rust-Ziel>.
set -euo pipefail
version=$(awk -F '"' '/^version = /{print $2; exit}' Cargo.toml)
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]
prefix="Gipfelsturm-$version"

# Nur die zur Laufzeit geladenen Streckenlieder aus src/audio/music.rs.
music=(
  wer-geht-heit-hoam.mp3
  ganslern-kitz-kocht.mp3
  lauberhorn-ruf-ins-tal.mp3
  saslong-alza-la-voce.mp3
  stelvio-trema-la-valle.mp3
  beaver-creek-above-the-divide.mp3
  kvitfjell-fjellet-kaller.mp3
  cortina-vola-sulle-tofane.mp3
  courchevel-les-tambours-de-leclipse.mp3
  zauchensee-eisenwind.mp3
  kandahar-stahlkante.mp3
  corviglia-engadiner-sturm.mp3
  nationale-vent-du-valais.mp3
)
copy_music() {
  local song
  mkdir -p "$1/assets"
  for song in "${music[@]}"; do
    test -s "assets/$song"
    cp "assets/$song" "$1/assets/"
  done
}
verify_music() {
  local song
  local files=("$1/assets/"*.mp3)
  [[ ${#files[@]} -eq ${#music[@]} ]]
  for song in "${music[@]}"; do
    cmp "assets/$song" "$1/assets/$song"
  done
}

# Die Dateien behalten ihre relativen Pfade aus QUELLEN.txt. Die Raster
# sind in den Binärdateien enthalten, die Kartenlinien liegen als CSV bei.
notices=(SPIELEN.txt LICENSE.txt LIZENZEN.txt QUELLEN.txt LIZENZEN-RUST.txt lizenzen/*.txt)
for data in art/*/DATEN.txt; do
  track=${data%/*}
  notices+=("$track"/*.txt "$track"/*.csv)
done
copy_notices() {
  local dir="$1" path
  mkdir -p "$dir"
  cp assets/Barlow-Lizenz.txt "$dir/Barlow-Lizenz.txt"
  for path in "${notices[@]}"; do
    if [[ "$path" == */* ]]; then
      mkdir -p "$dir/${path%/*}"
    fi
    cp "$path" "$dir/$path"
  done
}
verify_notices() {
  local dir="$1" path
  cmp assets/Barlow-Lizenz.txt "$dir/Barlow-Lizenz.txt"
  for path in "${notices[@]}"; do
    cmp "$path" "$dir/$path"
  done
}

mkdir dist
for system in windows linux macos; do
  copy_notices "$system/Gipfelsturm"
done
copy_music windows/Gipfelsturm
copy_music linux/Gipfelsturm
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
# Bundle-Ressourcen vor der Signatur einfügen. Track::local_mp3 sucht
# relativ zur ausführbaren Datei unter Contents/MacOS/assets.
copy_music "$app/Contents/Resources"
ln -s ../Resources/assets "$app/Contents/MacOS/assets"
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
for system in windows linux macos; do
  verify_notices "check/$system/Gipfelsturm"
done
verify_music check/windows/Gipfelsturm
verify_music check/linux/Gipfelsturm
verify_music "check/$app/Contents/MacOS"
(cd dist && shasum -a 256 *.zip *.tar.gz > SHA256SUMS.txt && shasum -a 256 -c SHA256SUMS.txt)
echo "VERSION=$version" >> "$GITHUB_ENV"
