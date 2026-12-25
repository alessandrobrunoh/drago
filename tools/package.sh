#!/bin/sh
# Prepares what leaves this computer, in the `dist` folder.
#
#   tools/package.sh game https://gioco.example.it    the game to send to players
#   tools/package.sh server                           the folder to copy on the VPS
#
# The game is made for the system the command runs on: macOS or Windows.
set -eu

cd "$(dirname "$0")/.."

# Programs remember the folders they were built in. Those of the person who
# prepares them, with their name inside, are nobody else's business.
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$HOME=/build"

game() {
    case "$1" in
    https://?*) ;;
    *)
        echo "l'indirizzo deve iniziare con https://" >&2
        exit 1
        ;;
    esac
    # The program remembers this address: players have nothing to configure.
    DRAGO_SERVER="${1%/}" cargo build --release --package drago
    case "$(uname -s)" in
    Darwin)
        app="dist/Drago di Cenere.app"
        rm -rf "$app" dist/drago-mac.zip
        mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
        cp tools/Info.plist "$app/Contents/"
        cp target/release/drago "$app/Contents/MacOS/"
        cp -R apps/client/assets "$app/Contents/Resources/"
        # The game looks for the images next to the program.
        ln -s ../Resources/assets "$app/Contents/MacOS/assets"
        codesign --force --sign - "$app"
        ditto -c -k --keepParent "$app" dist/drago-mac.zip
        echo "pronto: dist/drago-mac.zip"
        ;;
    MINGW* | MSYS*)
        folder="dist/Drago di Cenere"
        rm -rf "$folder"
        mkdir -p "$folder"
        cp target/release/drago.exe "$folder/"
        cp -R apps/client/assets "$folder/"
        echo "pronto: $folder"
        ;;
    *)
        echo "per ora il gioco si prepara solo su macOS e Windows" >&2
        exit 1
        ;;
    esac
}

# One file that runs on any 64-bit Intel or AMD Linux, built from any system.
server() {
    target=x86_64-unknown-linux-musl
    rustup target add "$target"
    linker=$(find "$(rustc --print sysroot)" -type f \
        \( -name rust-lld -o -name rust-lld.exe \) | head -n 1)
    CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER="$linker" \
        cargo build --release --package drago-server --target "$target"
    rm -rf dist/server
    mkdir -p dist
    cp -R deploy dist/server
    # Private settings live only on the VPS.
    rm -f dist/server/.env
    cp "target/$target/release/drago-server" dist/server/
    echo "pronto: dist/server"
}

case "${1:-} $#" in
"game 2") game "$2" ;;
"server 1") server ;;
*)
    echo "uso: tools/package.sh game https://... | tools/package.sh server" >&2
    exit 1
    ;;
esac
