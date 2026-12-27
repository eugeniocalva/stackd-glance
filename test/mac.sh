#!/bin/sh
# Starts the test build once per screen, in Apple's sandbox, and takes a picture. Fails if a screen never reports itself.
app="src-tauri/target/debug/bundle/macos/Stackd Glance.app"
exe="$app/Contents/MacOS/stackd-glance"
mkdir -p pictures
bad=0

# look <name> <screen>
look() {
  GLANCE_SHOW=$2 "$exe" > "pictures/$1.log" 2>&1 &
  pid=$!
  sleep 6
  screencapture -x "pictures/$1.png"
  footprint=$(footprint -p $pid 2>/dev/null | grep -m1 -oE "Footprint: [0-9.]+ [KMG]B")
  kill $pid; wait $pid 2>/dev/null
  if grep -q "ready: $2" "pictures/$1.log"; then echo "yes  $1  $footprint"; return 0; fi
  echo "NO   $1  $footprint"; cat "pictures/$1.log"; return 1
}

codesign -d --entitlements - "$app" 2>/dev/null
for screen in settings panel card; do look $screen $screen || bad=1; done

if [ $bad = 1 ]; then
  echo "Why? The same panel with other rights:"
  plist='<?xml version="1.0" encoding="UTF-8"?><!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd"><plist version="1.0"><dict>%s</dict></plist>'
  box='<key>com.apple.security.app-sandbox</key><true/>'
  net='<key>com.apple.security.network.client</key><true/>'
  printf "$plist" "$box$net" > /tmp/net.plist; codesign -f -s - --entitlements /tmp/net.plist "$app" 2>/dev/null; look panel-sandbox-and-network panel
  printf "$plist" "" > /tmp/none.plist; codesign -f -s - --entitlements /tmp/none.plist "$app" 2>/dev/null; look panel-without-sandbox panel
  log show --last 2m --style compact --predicate 'process == "stackd-glance" OR (sender == "Sandbox" AND eventMessage CONTAINS "stackd")' 2>/dev/null | grep -iE "deny|error|fail" | cut -c1-260 | head -25
fi
exit $bad
