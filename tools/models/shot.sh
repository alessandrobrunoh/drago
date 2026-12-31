#!/bin/sh
# A photograph of a page of this folder, without opening a browser:
#   tools/models/shot.sh /tmp/tank.png 'view.html?model=tank&still' [1200,800]
# The project has to be served first, from its root:
#   python3 -m http.server 8123 --bind 127.0.0.1
set -eu
out=$1
page=$2
size=${3:-1200,800}
home=$(mktemp -d)
trap 'rm -rf "$home"' EXIT
"${CHROME:-/Applications/Google Chrome.app/Contents/MacOS/Google Chrome}" \
  --headless=new --user-data-dir="$home" --no-first-run --use-angle=metal --hide-scrollbars --enable-logging=stderr \
  --force-device-scale-factor=1 --default-background-color=00000000 --window-size="$size" \
  --virtual-time-budget=20000 --screenshot="$out" \
  "http://127.0.0.1:8123/tools/models/$page" >"$home/log" 2>&1 || { cat "$home/log"; exit 1; }
# What the page has said: its mistakes are here.
grep -o 'CONSOLE.*' "$home/log" || true
