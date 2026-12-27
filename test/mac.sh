#!/bin/sh
# Starts the test build once per screen, in Apple's sandbox, and takes a picture. Fails if a screen never reports itself.
app="src-tauri/target/debug/bundle/macos/Stackd Glance.app"
exe="$app/Contents/MacOS/$(defaults read "$PWD/$app/Contents/Info" CFBundleExecutable)"
codesign -d --entitlements - "$app"
mkdir -p pictures
bad=0
for screen in settings panel card; do
  GLANCE_SHOW=$screen "$exe" > "pictures/$screen.log" 2>&1 &
  pid=$!
  sleep 8
  screencapture -x "pictures/$screen.png"
  ps -o rss= -p $pid | awk -v s=$screen '{printf "%s: %d MB\n", s, $1 / 1024}'
  kill $pid; wait $pid 2>/dev/null
  cat "pictures/$screen.log"
  grep -q "ready: $screen" "pictures/$screen.log" || { echo "NO  $screen never showed"; bad=1; }
done
exit $bad
