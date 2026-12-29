#!/bin/sh
# Prepares the game to send to the players, in the `dist` folder.
#
#   tools/package.sh game https://gioco.example.it
#
# The game is made for the system the command runs on: macOS, Windows or Linux.
# The server is not prepared here: GitHub Actions builds its image, see
# deploy/Dockerfile.
set -eu

cd "$(dirname "$0")/.."

# Programs remember the folders they were built in. Those of the person who
# prepares them, with their name inside, are nobody else's business.
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$HOME=/build"
case "$(uname -s)" in
MINGW* | MSYS*)
    # Without this the game asks for a library of Visual C++ that many computers
    # do not have. The flags are separated by a special character.
    CARGO_ENCODED_RUSTFLAGS="$CARGO_ENCODED_RUSTFLAGS$(printf '\037')-Ctarget-feature=+crt-static"
    ;;
esac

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
        # Without the hidden files with the attributes of macOS: unpacked with a
        # double click, one stays in the app and breaks its signature.
        ditto -c -k --norsrc --keepParent "$app" dist/drago-mac.zip
        echo "pronto: dist/drago-mac.zip"
        ;;
    MINGW* | MSYS*)
        rm -rf "dist/Drago di Cenere" dist/drago-windows.zip
        mkdir -p "dist/Drago di Cenere"
        cp target/release/drago.exe "dist/Drago di Cenere/"
        cp -R apps/client/assets "dist/Drago di Cenere/"
        # Windows has no `zip`: the one in PowerShell keeps the folder inside.
        powershell -NoProfile -Command \
            "Compress-Archive -Path 'dist/Drago di Cenere' -DestinationPath 'dist/drago-windows.zip'"
        echo "pronto: dist/drago-windows.zip"
        ;;
    Linux)
        rm -rf "dist/Drago di Cenere" dist/drago-linux.zip
        mkdir -p "dist/Drago di Cenere"
        cp target/release/drago "dist/Drago di Cenere/"
        cp -R apps/client/assets "dist/Drago di Cenere/"
        (cd dist && zip -qr drago-linux.zip "Drago di Cenere")
        echo "pronto: dist/drago-linux.zip"
        ;;
    *)
        echo "il gioco si prepara solo su macOS, Windows e Linux" >&2
        exit 1
        ;;
    esac
}

case "${1:-} $#" in
"game 2") game "$2" ;;
*)
    echo "uso: tools/package.sh game https://..." >&2
    exit 1
    ;;
esac
