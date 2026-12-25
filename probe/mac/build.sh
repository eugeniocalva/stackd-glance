#!/bin/sh
# Builds "Glance Test.app" for both kinds of Mac, signed for this computer only, with Apple's sandbox on.
set -eu
cd "$(dirname "$0")"
app="dist/Glance Test.app"
rm -rf dist
mkdir -p "$app/Contents/MacOS"
for cpu in arm64 x86_64; do
  swiftc -swift-version 5 -O -target "$cpu-apple-macos14.0" main.swift -o "dist/$cpu"
done
lipo -create dist/arm64 dist/x86_64 -output "$app/Contents/MacOS/GlanceTest"
cp Info.plist "$app/Contents/Info.plist"
codesign --force --sign - --entitlements sandbox.entitlements "$app"
codesign --verify --strict --verbose=2 "$app"
ditto -c -k --keepParent "$app" "dist/Glance-Test-Mac.zip"
