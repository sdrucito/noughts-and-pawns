#!/usr/bin/env bash
# Builds the release packages into ./release (next to assets/).
#
#   crates/build_release.sh                 linux + windows + web
#   crates/build_release.sh web             only the web build
#   crates/build_release.sh linux --cli     linux, plus the CLI binary
#   crates/build_release.sh web --fps       web build with the FPS counter on screen
#   crates/build_release.sh --version v0.2-demo   all three, zips named ...-v0.2-demo-<platform>.zip
#
# Options:
#   linux | windows | web   what to build (default: all three)
#   --cli                   also build the CLI (linux and windows only)
#   --fps                   show an FPS counter in the game (for testing)
#   --version LABEL         label put in the zip names, e.g. v0.1, v1, v0.2-demo
#   --no-zip                do not create the .zip files
#   --clean                 delete release/ before building
#   -h, --help              show this text
set -euo pipefail

NAME="noughts-and-pawns"
APP_PKG="noughts-and-pawns-bevy_app"
CLI_PKG="noughts-and-pawns-cli_app"
WIN_TARGET="x86_64-pc-windows-gnu"
WEB_TARGET="wasm32-unknown-unknown"
WEB_PROFILE="web-release"

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="$ROOT/release"
TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"
cd "$ROOT"

# bevy_embedded_assets reads the assets from here, whatever the target dir is.
export BEVY_ASSET_PATH="$ROOT/assets"

step() { printf '\n==> %s\n' "$*"; }
warn() { printf 'warning: %s\n' "$*" >&2; }
die()  { printf 'error: %s\n' "$*" >&2; exit 1; }

usage() { sed -n '2,17p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'; }

want_linux=0 want_windows=0 want_web=0 want_cli=0 want_fps=0 want_zip=1 want_clean=0
version="" version_given=0
while (( $# )); do
    case "$1" in
        linux)   want_linux=1 ;;
        windows) want_windows=1 ;;
        web)     want_web=1 ;;
        all)     want_linux=1 want_windows=1 want_web=1 ;;
        --cli)   want_cli=1 ;;
        --fps)   want_fps=1 ;;
        --no-zip) want_zip=0 ;;
        --clean) want_clean=1 ;;
        --version)
            (( $# >= 2 )) || die "--version needs a label, e.g. --version v0.2-demo"
            version="$2" version_given=1; shift ;;
        --version=*) version="${1#--version=}" version_given=1 ;;
        -h|--help) usage; exit 0 ;;
        *) usage >&2; die "unknown argument: $1" ;;
    esac
    shift
done
if (( ! want_linux && ! want_windows && ! want_web )); then
    want_linux=1 want_windows=1 want_web=1
fi
if (( want_cli && ! want_linux && ! want_windows )); then
    warn "--cli does nothing for the web build"
    want_cli=0
fi

# Label for the zip names: letters, digits, dots, dashes, underscores.
if (( version_given )); then
    [[ "$version" =~ ^[A-Za-z0-9][A-Za-z0-9._-]*$ ]] \
        || die "invalid version label '$version' (use letters, digits, '.', '-' and '_', e.g. v0.2-demo)"
fi
ZIP_PREFIX="$NAME${version:+-$version}"

PKGS=(-p "$APP_PKG")
if (( want_cli )); then PKGS+=(-p "$CLI_PKG"); fi

FEATURES=()
if (( want_fps )); then FEATURES+=(--features "$APP_PKG/fps_counter"); fi

WEB_CONFIG=(
    --config "profile.$WEB_PROFILE.inherits=\"release\""
    --config "profile.$WEB_PROFILE.opt-level=\"z\""
    --config "profile.$WEB_PROFILE.lto=\"fat\""
    --config "profile.$WEB_PROFILE.codegen-units=1"
    --config "profile.$WEB_PROFILE.strip=true"
)

need_cmd() {
    command -v "$1" >/dev/null 2>&1 || die "'$1' not found. $2"
}

need_rust_target() {
    command -v rustup >/dev/null 2>&1 || return 0
    local installed
    installed="$(rustup target list --installed)"
    grep -qx "$1" <<<"$installed" \
        || die "Rust target $1 is missing. Run: rustup target add $1"
}

preflight() {
    need_cmd cargo "Install Rust from https://rustup.rs"
    [[ -f "$ROOT/Cargo.toml" && -d "$ROOT/assets" ]] || die "run this from the project (Cargo.toml and assets/ not found in $ROOT)"

    if (( want_zip )) && ! command -v zip >/dev/null 2>&1; then
        warn "zip not found, skipping the .zip files (sudo dnf install zip)"
        want_zip=0
    fi

    if (( want_windows )); then
        need_cmd x86_64-w64-mingw32-gcc "Install it with: sudo dnf install mingw64-gcc"
        need_cmd x86_64-w64-mingw32-windres "Install it with: sudo dnf install mingw64-binutils"
        need_rust_target "$WIN_TARGET"
        [[ "$ROOT" =~ ^[-A-Za-z0-9_./]+$ ]] \
            || die "the project path breaks the Windows resource compiler (characters like '&' or spaces): $ROOT
       Rename the folder (for example Noughts-and-Pawns) and run again."
    fi

    if (( want_web )); then
        need_rust_target "$WEB_TARGET"
        local wanted
        wanted="$(awk '/^name = "wasm-bindgen"$/ { getline; split($0, a, "\""); print a[2]; exit }' Cargo.lock)"
        need_cmd wasm-bindgen "Install it with: cargo install wasm-bindgen-cli --version ${wanted:-<version>} --locked"
        if [[ -n "$wanted" ]]; then
            local have
            have="$(wasm-bindgen --version | awk '{ print $2 }')"
            [[ "$have" == "$wanted" ]] \
                || die "wasm-bindgen $have is installed but Cargo.lock uses $wanted. Run: cargo install wasm-bindgen-cli --version $wanted --locked --force"
        fi
        command -v wasm-opt >/dev/null 2>&1 \
            || warn "wasm-opt not found: the web build will be bigger (sudo dnf install binaryen)"
    fi
}

# Warns if the assets are not inside the binary (they would be missing at runtime).
check_embedded() {
    local probe
    probe="$(find "$ROOT/assets" -type f -name '*.ttf' -printf '%f\n' -quit)"
    [[ -n "$probe" ]] || return 0
    grep -aqF "$probe" "$1" || warn "$1 does not seem to contain the embedded assets"
}

make_zip() {
    local archive="$OUT/$ZIP_PREFIX-$1.zip"
    rm -f "$archive"
    (( want_zip )) || return 0
    (cd "$2" && zip -qr "$archive" .)
}

build_linux() {
    step "Linux"
    cargo build --release "${PKGS[@]}" "${FEATURES[@]}"
    local dir="$OUT/linux"
    rm -rf "$dir"; mkdir -p "$dir"
    install -m 755 "$TARGET_DIR/release/$APP_PKG" "$dir/$NAME"
    if (( want_cli )); then install -m 755 "$TARGET_DIR/release/$CLI_PKG" "$dir/$NAME-cli"; fi
    check_embedded "$dir/$NAME"
    make_zip linux "$dir"
}

build_windows() {
    step "Windows"
    cargo build --release --target "$WIN_TARGET" "${PKGS[@]}" "${FEATURES[@]}"
    local bin="$TARGET_DIR/$WIN_TARGET/release"
    local dir="$OUT/windows"
    rm -rf "$dir"; mkdir -p "$dir"
    install -m 755 "$bin/$APP_PKG.exe" "$dir/$NAME.exe"
    if (( want_cli )); then install -m 755 "$bin/$CLI_PKG.exe" "$dir/$NAME-cli.exe"; fi
    check_embedded "$dir/$NAME.exe"
    make_zip windows "$dir"
}

write_index_html() {
    cat > "$1/index.html" <<'HTML'
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1, maximum-scale=1, user-scalable=no">
  <title>Noughts&amp;Pawns</title>
  <style>
    html { background: #2b1d12; }
    html, body {
      margin: 0; width: 100%; height: 100%; overflow: hidden;
      overscroll-behavior: none; user-select: none; -webkit-user-select: none;
      -webkit-touch-callout: none; -webkit-tap-highlight-color: transparent;
    }
    canvas { display: block; touch-action: none; outline: none; }
    #loading, #rotate {
      position: fixed; inset: 0; display: flex; align-items: center; justify-content: center;
      box-sizing: border-box; padding: 24px; text-align: center;
      color: #f2ebd9; font: 700 24px/1.3 sans-serif;
    }
    /* behind the canvas: visible only until the game draws its first frame */
    #loading { z-index: -1; }
    /* the game is landscape only */
    #rotate { z-index: 10; display: none; background: #2b1d12; }
    @media (orientation: portrait) and (pointer: coarse) { #rotate { display: flex; } }
  </style>
</head>
<body>
  <div id="loading">Loading...</div>
  <div id="rotate">Please rotate your device to play</div>
  <script type="module">
    import init from './game.js';
    init();
  </script>
</body>
</html>
HTML
}

build_web() {
    step "Web"
    cargo build --profile "$WEB_PROFILE" --target "$WEB_TARGET" -p "$APP_PKG" "${FEATURES[@]}" "${WEB_CONFIG[@]}"
    local wasm="$TARGET_DIR/$WEB_TARGET/$WEB_PROFILE/$APP_PKG.wasm"
    local dir="$OUT/web"
    rm -rf "$dir"; mkdir -p "$dir"

    wasm-bindgen --target web --no-typescript --out-name game --out-dir "$dir" "$wasm"

    if command -v wasm-opt >/dev/null 2>&1; then
        step "wasm-opt"
        if wasm-opt -Oz \
            --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext \
            --enable-mutable-globals --enable-reference-types --enable-multivalue \
            "$dir/game_bg.wasm" -o "$dir/game_bg.opt.wasm"; then
            mv "$dir/game_bg.opt.wasm" "$dir/game_bg.wasm"
        else
            rm -f "$dir/game_bg.opt.wasm"
            warn "wasm-opt failed, keeping the unoptimized wasm"
        fi
    fi

    write_index_html "$dir"
    check_embedded "$dir/game_bg.wasm"
    make_zip web "$dir"
}

preflight

if (( want_clean )); then
    [[ "$OUT" == "$ROOT/release" ]] && rm -rf "$OUT"
fi
mkdir -p "$OUT"

if (( want_linux ));   then build_linux;   fi
if (( want_windows )); then build_windows; fi
if (( want_web ));     then build_web;     fi

step "Done: $OUT${version:+ (version $version)}"
(cd "$OUT" && du -sh -- * | sed 's/^/    /')