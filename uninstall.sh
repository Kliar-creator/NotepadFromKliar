#!/usr/bin/env bash
# Удаляет Notepad from Kliar, установленный install.sh.
set -euo pipefail

APP_ID="io.github.kliar.NotepadFromKliar"
BIN_NAME="notepad-from-kliar"

BIN_DIR="${XDG_BIN_HOME:-$HOME/.local/bin}"
DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}"
CONFIG_DIR="${XDG_CONFIG_HOME:-$HOME/.config}"

APPS_DIR="$DATA_DIR/applications"
ICON_ROOT="$DATA_DIR/icons/hicolor"
ICON_SIZES=(16 22 24 32 48 64 128 256 512)
SERVICEMENUS_DIR="$DATA_DIR/kio/servicemenus"
MIMEAPPS="$CONFIG_DIR/mimeapps.list"

echo "==> Удаление файлов приложения…"
rm -f "$BIN_DIR/$BIN_NAME"
rm -f "$ICON_ROOT/scalable/apps/$APP_ID.svg"
for size in "${ICON_SIZES[@]}"; do
    rm -f "$ICON_ROOT/${size}x${size}/apps/$APP_ID.png"
done
rm -f "$APPS_DIR/$APP_ID.desktop"
rm -f "$SERVICEMENUS_DIR/open-in-notepad-from-kliar.desktop"

if [ -f "$MIMEAPPS" ] && grep -qF "$APP_ID.desktop" "$MIMEAPPS"; then
    echo "==> Очистка ассоциаций в $MIMEAPPS…"
    tmp_file="$(mktemp)"
    APP_DESKTOP="$APP_ID.desktop" awk '
        function strip_app(value,    n, i, part, out) {
            n = split(value, parts, ";");
            out = "";
            for (i = 1; i <= n; i++) {
                part = parts[i];
                if (part != "" && part != ENVIRON["APP_DESKTOP"])
                    out = out part ";";
            }
            return out;
        }
        {
            eq = index($0, "=");
            if (eq > 0 && index(substr($0, eq + 1), ENVIRON["APP_DESKTOP"]) > 0) {
                key = substr($0, 1, eq);
                value = substr($0, eq + 1);
                new_value = strip_app(value);
                if (new_value != "")
                    print key new_value;
            } else {
                print $0;
            }
        }
    ' "$MIMEAPPS" > "$tmp_file"
    cat "$tmp_file" > "$MIMEAPPS"
    rm -f "$tmp_file"
fi

echo "==> Обновление кэшей рабочего стола…"
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$APPS_DIR" >/dev/null 2>&1 || true
fi
if command -v gtk4-update-icon-cache >/dev/null 2>&1 && [ -d "$ICON_ROOT" ]; then
    gtk4-update-icon-cache -f -t "$ICON_ROOT" >/dev/null 2>&1 || true
fi
if command -v kbuildsycoca6 >/dev/null 2>&1; then
    kbuildsycoca6 --noincremental >/dev/null 2>&1 || true
fi

echo "Готово! Notepad from Kliar удалён."
