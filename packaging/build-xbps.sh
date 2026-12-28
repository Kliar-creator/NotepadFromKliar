#!/usr/bin/env bash
# Собирает .xbps-пакет для Void Linux (установка через XBPS).
# Требует xbps-create (пакет xbps), Cargo и gtk4-devel.
set -euo pipefail

APP_ID="io.github.kliar.NotepadFromKliar"
BIN_NAME="notepad-from-kliar"
SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)"
ROOT_DIR="$(cd -- "$SCRIPT_DIR/.." && pwd -P)"
cd "$ROOT_DIR"

if ! command -v cargo >/dev/null 2>&1; then
    echo "Ошибка: не найден cargo. Установите Rust (xbps-install rust cargo)." >&2
    exit 1
fi
if ! command -v xbps-create >/dev/null 2>&1; then
    echo "Ошибка: не найден xbps-create. Установите пакет xbps." >&2
    exit 1
fi

VERSION="$(sed -n 's/^version[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' Cargo.toml | head -n 1)"
if [ -z "$VERSION" ]; then
    echo "Ошибка: не удалось определить версию из Cargo.toml." >&2
    exit 1
fi
PKG_REVISION="${PKG_REVISION:-1}"

if command -v xbps-uhelper >/dev/null 2>&1; then
    ARCH="$(xbps-uhelper arch)"
else
    ARCH="$(uname -m)"
fi

echo "==> Сборка release-бинарника…"
cargo build --release --locked

mkdir -p "$ROOT_DIR/dist"
STAGE="$(mktemp -d "$ROOT_DIR/dist/.xbps-stage.XXXXXX")"
trap 'rm -rf "$STAGE"' EXIT

echo "==> Сборка пакета $BIN_NAME ${VERSION}_${PKG_REVISION} ($ARCH)…"
install -d \
    "$STAGE/usr/bin" \
    "$STAGE/usr/share/applications" \
    "$STAGE/usr/share/kio/servicemenus" \
    "$STAGE/usr/share/doc/$BIN_NAME" \
    "$STAGE/usr/share/licenses/$BIN_NAME"

install -m 0755 "target/release/$BIN_NAME" "$STAGE/usr/bin/$BIN_NAME"
install -m 0644 LICENSE "$STAGE/usr/share/licenses/$BIN_NAME/LICENSE"
install -m 0644 README.md CHANGELOG.md "$STAGE/usr/share/doc/$BIN_NAME/"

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

# Скрипт метаданных XBPS: обновляет кэш иконок и базу .desktop-файлов.
write_meta_script() {
    local action="$1" path="$2"
    cat > "$path" <<EOF
#!/bin/sh
export PATH="/bin:/sbin:/usr/bin:/usr/sbin:/usr/local/bin:/usr/local/sbin"

TRIGGERSDIR="./usr/libexec/xbps-triggers"
ACTION="\$1"
PKGNAME="\$2"
VERSION="\$3"
UPDATE="\$4"
CONF_FILE="\$5"
ARCH="\$6"
export gtk_iconcache_dirs="/usr/share/icons/hicolor"

case "\${ACTION}" in
pre)
	;;
post)
	if [ -x "\${TRIGGERSDIR}/gtk-icon-cache" ]; then
		"\${TRIGGERSDIR}/gtk-icon-cache" run post-${action} "\${PKGNAME}" "\${VERSION}" "\${UPDATE}" "\${CONF_FILE}"
		[ \$? -ne 0 ] && exit \$?
	fi
	if [ -x "\${TRIGGERSDIR}/update-desktopdb" ]; then
		"\${TRIGGERSDIR}/update-desktopdb" run post-${action} "\${PKGNAME}" "\${VERSION}" "\${UPDATE}" "\${CONF_FILE}"
		[ \$? -ne 0 ] && exit \$?
	fi
	;;
esac
exit 0
EOF
    chmod 0755 "$path"
}
write_meta_script install "$STAGE/INSTALL"
write_meta_script remove "$STAGE/REMOVE"

DESC="Simple text editor in the spirit of Windows Notepad (GTK 4)"
LONG_DESC="Notepad from Kliar is a lightweight GTK 4 text editor with a Russian
interface, search and replace, encoding and newline selection, and
desktop integration (file associations and a KDE Dolphin service menu)."
DEPS="gtk4>=4.10 hicolor-icon-theme>=0 desktop-file-utils>=0"
OUTPUT="$ROOT_DIR/dist/${BIN_NAME}-${VERSION}_${PKG_REVISION}.${ARCH}.xbps"
rm -f "$OUTPUT"

(
    cd "$ROOT_DIR/dist"
    xbps-create \
        --architecture "$ARCH" \
        --pkgver "${BIN_NAME}-${VERSION}_${PKG_REVISION}" \
        --desc "$DESC" \
        --long-desc "$LONG_DESC" \
        --dependencies "$DEPS" \
        --maintainer "Kliar-creator <284760659+Kliar-creator@users.noreply.github.com>" \
        --homepage "https://github.com/Kliar-creator/NotepadFromKliar" \
        --license "MIT" \
        --changelog "https://raw.githubusercontent.com/Kliar-creator/NotepadFromKliar/main/CHANGELOG.md" \
        --tags "editors" \
        --quiet \
        "$STAGE"
)

echo "Готово: $OUTPUT"
