#!/usr/bin/env bash
# Собирает .deb-пакет для Debian/Ubuntu (установка через APT).
# Требует dpkg-deb (пакет dpkg) и Cargo.
set -euo pipefail

APP_ID="io.github.kliar.NotepadFromKliar"
BIN_NAME="notepad-from-kliar"
SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)"
ROOT_DIR="$(cd -- "$SCRIPT_DIR/.." && pwd -P)"
cd "$ROOT_DIR"

if ! command -v cargo >/dev/null 2>&1; then
    echo "Ошибка: не найден cargo. Установите Rust (https://rustup.rs)." >&2
    exit 1
fi
if ! command -v dpkg-deb >/dev/null 2>&1; then
    echo "Ошибка: не найден dpkg-deb. Установите пакет dpkg (Debian/Ubuntu)." >&2
    exit 1
fi

VERSION="$(sed -n 's/^version[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' Cargo.toml | head -n 1)"
if [ -z "$VERSION" ]; then
    echo "Ошибка: не удалось определить версию из Cargo.toml." >&2
    exit 1
fi

if command -v dpkg >/dev/null 2>&1; then
    ARCH="$(dpkg --print-architecture)"
else
    case "$(uname -m)" in
        x86_64) ARCH="amd64" ;;
        aarch64 | arm64) ARCH="arm64" ;;
        armv7l) ARCH="armhf" ;;
        *) ARCH="$(uname -m)" ;;
    esac
fi

echo "==> Сборка release-бинарника…"
cargo build --release --locked

mkdir -p "$ROOT_DIR/dist"
STAGE="$(mktemp -d "$ROOT_DIR/dist/.deb-stage.XXXXXX")"
trap 'rm -rf "$STAGE"' EXIT

echo "==> Сборка пакета $BIN_NAME $VERSION ($ARCH)…"
install -d \
    "$STAGE/DEBIAN" \
    "$STAGE/usr/bin" \
    "$STAGE/usr/share/applications" \
    "$STAGE/usr/share/kio/servicemenus" \
    "$STAGE/usr/share/doc/$BIN_NAME"

install -m 0755 "target/release/$BIN_NAME" "$STAGE/usr/bin/$BIN_NAME"
install -m 0644 LICENSE "$STAGE/usr/share/doc/$BIN_NAME/copyright"

for size in 16 22 24 32 48 64 128 256 512; do
    install -Dm0644 "assets/icons/${size}x${size}.png" \
        "$STAGE/usr/share/icons/hicolor/${size}x${size}/apps/$APP_ID.png"
done

sed "s|@BIN@|/usr/bin/$BIN_NAME|g" \
    "assets/$APP_ID.desktop.in" > "$STAGE/usr/share/applications/$APP_ID.desktop"
chmod 0644 "$STAGE/usr/share/applications/$APP_ID.desktop"

sed "s|@BIN@|/usr/bin/$BIN_NAME|g" \
    "assets/open-in-notepad-from-kliar.desktop.in" \
    > "$STAGE/usr/share/kio/servicemenus/open-in-notepad-from-kliar.desktop"
chmod 0755 "$STAGE/usr/share/kio/servicemenus/open-in-notepad-from-kliar.desktop"

if command -v desktop-file-validate >/dev/null 2>&1; then
    desktop-file-validate "$STAGE/usr/share/applications/$APP_ID.desktop"
fi

INSTALLED_SIZE="$(du -sk "$STAGE/usr" | cut -f1)"

cat > "$STAGE/DEBIAN/control" <<EOF
Package: $BIN_NAME
Version: $VERSION
Section: editors
Priority: optional
Architecture: $ARCH
Maintainer: Kliar-creator <284760659+Kliar-creator@users.noreply.github.com>
Installed-Size: $INSTALLED_SIZE
Depends: libgtk-4-1 (>= 4.10)
Recommends: xdg-utils, desktop-file-utils, kio
Homepage: https://github.com/Kliar-creator/NotepadFromKliar
Description: simple text editor in the spirit of Windows Notepad
 Notepad from Kliar is a lightweight GTK 4 text editor with a Russian
 interface, search and replace, encoding and newline selection, and
 desktop integration (file associations and a KDE Dolphin service menu).
EOF

cat > "$STAGE/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database -q /usr/share/applications || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor || true
elif command -v gtk4-update-icon-cache >/dev/null 2>&1; then
    gtk4-update-icon-cache -q -t -f /usr/share/icons/hicolor || true
fi
exit 0
EOF
chmod 0755 "$STAGE/DEBIAN/postinst"

cat > "$STAGE/DEBIAN/postrm" <<'EOF'
#!/bin/sh
set -e
if [ "$1" = "remove" ] || [ "$1" = "purge" ]; then
    if command -v update-desktop-database >/dev/null 2>&1; then
        update-desktop-database -q /usr/share/applications || true
    fi
    if command -v gtk-update-icon-cache >/dev/null 2>&1; then
        gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor || true
    elif command -v gtk4-update-icon-cache >/dev/null 2>&1; then
        gtk4-update-icon-cache -q -t -f /usr/share/icons/hicolor || true
    fi
fi
exit 0
EOF
chmod 0755 "$STAGE/DEBIAN/postrm"

(
    cd "$STAGE"
    find usr -type f -print0 | sort -z | xargs -0 md5sum > DEBIAN/md5sums
)
chmod 0644 "$STAGE/DEBIAN/control" "$STAGE/DEBIAN/md5sums"

OUTPUT="$ROOT_DIR/dist/${BIN_NAME}_${VERSION}_${ARCH}.deb"
rm -f "$OUTPUT"
dpkg-deb --build --root-owner-group "$STAGE" "$OUTPUT" >/dev/null

echo "Готово: $OUTPUT"
