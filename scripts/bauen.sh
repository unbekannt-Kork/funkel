#!/bin/bash
# Baut Funkel.app (Release), signiert fest und legt sie nach target/bundle/Funkel.app.
# Fest signiert heißt: die Freigaben (Bedienungshilfen, Mikrofon) bleiben bei jeder neuen
# Fassung erhalten. Mit einer Wegwerf-Signatur (ad hoc) vergisst macOS sie jedes Mal.
set -euo pipefail
cd "$(dirname "$0")/.."
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
# Zertifikat: FUNKEL_ZERTIFIKAT oder das erste „Apple Development“ im Schlüsselbund (fest, Freigaben bleiben)
ZERT="${FUNKEL_ZERTIFIKAT:-$(security find-identity -v -p codesigning | sed -n 's/.*"\(Apple Development[^"]*\)".*/\1/p' | head -1)}"
[ -n "$ZERT" ] || { echo "Kein Signier-Zertifikat gefunden (FUNKEL_ZERTIFIKAT setzen)"; exit 1; }
cargo build --release
APP=target/bundle/Funkel.app
rm -rf "$APP"; mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp target/release/funkel "$APP/Contents/MacOS/funkel"
cp ressourcen/menueleiste.png ressourcen/icon.icns ressourcen/logo.png ressourcen/archivo-normal.ttf ressourcen/archivo-fett.ttf ressourcen/OFL-archivo.txt "$APP/Contents/Resources/"
cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleIdentifier</key><string>de.theostudio.funkel</string>
  <key>CFBundleName</key><string>Funkel</string>
  <key>CFBundleDisplayName</key><string>Funkel</string>
  <key>CFBundleExecutable</key><string>funkel</string>
  <key>CFBundleIconFile</key><string>icon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>LSMinimumSystemVersion</key><string>13.0</string>
  <key>LSUIElement</key><true/>
  <key>NSMicrophoneUsageDescription</key><string>Funkel hört nur zu, solange du diktierst. Der Ton bleibt auf diesem Mac.</string>
</dict>
</plist>
PLIST
xattr -cr "$APP"
codesign --force --entitlements Entitlements.plist --sign "$ZERT" --identifier de.theostudio.funkel "$APP"
codesign -v "$APP"
echo "Gebaut: $APP (Version $VERSION)"
codesign -dr - "$APP" 2>&1 | tail -1
