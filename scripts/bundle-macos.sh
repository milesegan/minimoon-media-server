#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP_NAME="MiniMoon Media Server"
OUT_DIR="$ROOT/build"
BUILD_PROFILE="--release"
SIGN_IDENTITY="-"
MAKE_DMG=0

usage() {
    cat <<EOF
usage: $(basename "$0") [options]

Builds a packaged macOS app bundle (MiniMoon Media Server.app).

options:
  --dev                  build with --dev instead of --release
  --dmg                  also package a .dmg disk image
  --sign <identity>      codesign identity (default: "-" for ad-hoc signing)
  --out <dir>            output directory (default: ./build)
  -h, --help             show this help
EOF
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        --dev)
            BUILD_PROFILE="--dev"
            shift
            ;;
        --dmg)
            MAKE_DMG=1
            shift
            ;;
        --sign)
            [[ $# -ge 2 ]] || { echo "error: --sign requires a value" >&2; exit 1; }
            SIGN_IDENTITY="$2"
            shift 2
            ;;
        --out)
            [[ $# -ge 2 ]] || { echo "error: --out requires a value" >&2; exit 1; }
            OUT_DIR="$2"
            shift 2
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            echo "error: unknown option: $1" >&2
            usage >&2
            exit 1
            ;;
    esac
done

VERSION="$(sed -n 's/^pub const VERSION: str = "\([^"]*\)".*/\1/p' "$ROOT/packages/core/lib.blood" | head -n 1)"
if [[ -z "$VERSION" ]]; then
    echo "error: couldn't read VERSION from packages/core/lib.blood" >&2
    exit 1
fi

mkdir -p "$OUT_DIR"
OUT_DIR="$(cd "$OUT_DIR" && pwd)"

APP_BUNDLE="$OUT_DIR/$APP_NAME.app"
CONTENTS="$APP_BUNDLE/Contents"
MACOS_DIR="$CONTENTS/MacOS"
RESOURCES_DIR="$CONTENTS/Resources"

rm -rf "$APP_BUNDLE"
mkdir -p "$MACOS_DIR" "$RESOURCES_DIR"

echo "==> Building $APP_NAME $VERSION ($BUILD_PROFILE)..."
(cd "$ROOT" && blood build "$BUILD_PROFILE" minimoon.app.main -o "$MACOS_DIR/$APP_NAME")

echo "==> Assembling app bundle..."
cp "$ROOT/packaging/macos/icon.icns" "$RESOURCES_DIR/icon.icns"
cp "$ROOT/packaging/macos/Assets.car" "$RESOURCES_DIR/Assets.car"
sed "s/@VERSION@/$VERSION/g" "$ROOT/packaging/macos/Info.plist.in" > "$CONTENTS/Info.plist"
plutil -lint "$CONTENTS/Info.plist" >/dev/null

echo "==> Signing bundle (identity: $SIGN_IDENTITY)..."
if [[ "$SIGN_IDENTITY" == "-" ]]; then
    codesign --force --deep --sign - "$APP_BUNDLE"
else
    codesign --force --deep --options runtime --sign "$SIGN_IDENTITY" "$APP_BUNDLE"
fi
codesign --verify --deep --strict "$APP_BUNDLE"

echo "Built: $APP_BUNDLE"

if [[ "$MAKE_DMG" -eq 1 ]]; then
    DMG_PATH="$OUT_DIR/MiniMoon-Media-Server-$VERSION.dmg"
    STAGE_DIR="$(mktemp -d "$OUT_DIR/.dmg-stage.XXXXXX")"
    trap 'rm -rf "$STAGE_DIR"' EXIT

    echo "==> Creating DMG..."
    cp -R "$APP_BUNDLE" "$STAGE_DIR/"
    ln -s /Applications "$STAGE_DIR/Applications"
    rm -f "$DMG_PATH"
    hdiutil create \
        -volname "$APP_NAME" \
        -srcfolder "$STAGE_DIR" \
        -ov \
        -format UDZO \
        "$DMG_PATH" >/dev/null
    echo "Built: $DMG_PATH"
fi
