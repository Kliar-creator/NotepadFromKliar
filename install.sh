#!/usr/bin/env bash
# Устанавливает Notepad from Kliar для текущего пользователя.
set -euo pipefail

APP_ID="io.github.kliar.NotepadFromKliar"
BIN_NAME="notepad-from-kliar"
SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)"

BIN_DIR="${XDG_BIN_HOME:-$HOME/.local/bin}"
DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}"
CONFIG_DIR="${XDG_CONFIG_HOME:-$HOME/.config}"

APPS_DIR="$DATA_DIR/applications"
ICON_ROOT="$DATA_DIR/icons/hicolor"
ICON_SIZES=(16 22 24 32 48 64 128 256 512)
SERVICEMENUS_DIR="$DATA_DIR/kio/servicemenus"
MIMEAPPS="$CONFIG_DIR/mimeapps.list"

# Типы, для которых приложение становится обработчиком по умолчанию
# (двойной клик открывает файл в Notepad from Kliar). Остальные текстовые
# и программные типы перечислены в .desktop-файле и доступны через
# «Открыть с помощью…», но не перехватываются.
DEFAULT_MIME_TYPES=(
    "text/plain"
    "text/markdown"
    "text/csv"
    "text/tab-separated-values"
    "text/x-log"
    "text/x-nfo"
    "text/x-rst"
    "text/vtt"
    "application/x-subrip"
    "application/json"
    "application/xml"
    "application/yaml"
    "application/toml"
)

if ! command -v cargo >/dev/null 2>&1; then
    echo "Ошибка: не найден cargo. Установите Rust (https://rustup.rs) и повторите." >&2
    exit 1
fi

echo "==> Сборка release-версии…"
cd "$SCRIPT_DIR"
cargo build --release --locked

echo "==> Установка файлов в $HOME/.local…"
install -d "$BIN_DIR" "$ICON_ROOT" "$APPS_DIR" "$SERVICEMENUS_DIR"

install -m 0755 "target/release/$BIN_NAME" "$BIN_DIR/$BIN_NAME"
# Удаляем старую SVG-иконку, если она осталась от предыдущей установки.
rm -f "$ICON_ROOT/scalable/apps/$APP_ID.svg"
for size in "${ICON_SIZES[@]}"; do
    install -d "$ICON_ROOT/${size}x${size}/apps"
    install -m 0644 "assets/icons/${size}x${size}.png" \
        "$ICON_ROOT/${size}x${size}/apps/$APP_ID.png"
done

escape_sed() {
    printf '%s' "$1" | sed -e 's/[\\&|]/\\&/g'
}
BIN_PATH="$(escape_sed "$BIN_DIR/$BIN_NAME")"

sed "s|@BIN@|$BIN_PATH|g" \
    "assets/$APP_ID.desktop.in" > "$APPS_DIR/$APP_ID.desktop"
chmod 0644 "$APPS_DIR/$APP_ID.desktop"

sed "s|@BIN@|$BIN_PATH|g" \
    "assets/open-in-notepad-from-kliar.desktop.in" \
    > "$SERVICEMENUS_DIR/open-in-notepad-from-kliar.desktop"
# Пользовательские сервисные меню KDE должны быть исполняемыми.
chmod 0755 "$SERVICEMENUS_DIR/open-in-notepad-from-kliar.desktop"

if command -v desktop-file-validate >/dev/null 2>&1; then
    desktop-file-validate "$APPS_DIR/$APP_ID.desktop"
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

echo "==> Назначение обработчиков по умолчанию…"
if command -v xdg-mime >/dev/null 2>&1; then
    # stderr подавляем: в некоторых системах xdg-mime ругается на отсутствие
    # необязательного qtpaths, хотя ассоциации всё равно записываются.
    if ! xdg-mime default "$APP_ID.desktop" "${DEFAULT_MIME_TYPES[@]}" 2>/dev/null; then
        echo "Предупреждение: xdg-mime не смог назначить ассоциации файлов." >&2
    fi
else
    echo "Предупреждение: xdg-mime не найден; ассоциации файлов не настроены." >&2
fi

cat <<EOF

Готово! Notepad from Kliar установлен.

  Бинарник:   $BIN_DIR/$BIN_NAME
  Ярлык:      $APPS_DIR/$APP_ID.desktop
  Иконка:     $ICON_ROOT/<размер>/apps/$APP_ID.png (16–512 px)
  Меню Dolphin: $SERVICEMENUS_DIR/open-in-notepad-from-kliar.desktop

Теперь:
  • двойной клик по .txt и другим текстовым документам открывает Notepad from Kliar;
  • в контекстном меню файла (Действия → Открыть в Notepad from Kliar)
    или в подменю «Открыть с помощью» доступен запуск вручную;
  • команда $BIN_NAME запускает пустое окно (если $BIN_DIR есть в PATH).
EOF
