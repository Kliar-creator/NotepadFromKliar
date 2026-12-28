#!/usr/bin/env bash
# Создаёт и подписывает репозиторий pacman.
# Использование: build-arch.sh <каталог с .pkg.tar.zst> <каталог репозитория> [arch]
# Требует repo-add, gpg и импортированный секретный ключ.
set -euo pipefail

SRC="${1:?не указан каталог с пакетами}"
OUT="${2:?не указан каталог репозитория}"
ARCH="${3:-x86_64}"
REPO_NAME="notepad-from-kliar"

shopt -s nullglob
PKGS=("$SRC"/*.pkg.tar.zst)
shopt -u nullglob
if [ "${#PKGS[@]}" -eq 0 ]; then
    echo "Ошибка: в $SRC нет .pkg.tar.zst-файлов." >&2
    exit 1
fi
for tool in repo-add gpg; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "Ошибка: не найдена команда $tool." >&2
        exit 1
    fi
done

KEY_ID="${GPG_KEY_ID:-}"
if [ -z "$KEY_ID" ]; then
    KEY_ID="$(gpg --list-secret-keys --with-colons | awk -F: '$1 == "sec" { print $5; exit }')"
fi
if [ -z "$KEY_ID" ]; then
    echo "Ошибка: в связке ключей нет секретного GPG-ключа для подписи." >&2
    exit 1
fi

OUT_ARCH="$OUT/$ARCH"
rm -rf "$OUT"
mkdir -p "$OUT_ARCH"
cp "${PKGS[@]}" "$OUT_ARCH/"
cd "$OUT_ARCH"

for pkg in *.pkg.tar.zst; do
    gpg --batch --yes --local-user "$KEY_ID" --detach-sign --no-armor "$pkg"
done

repo-add --sign --key "$KEY_ID" "$REPO_NAME.db.tar.gz" *.pkg.tar.zst

# repo-add создаёт .db и .files как симлинки; для GitHub Pages нужны обычные файлы.
for entry in "$REPO_NAME.db" "$REPO_NAME.files"; do
    if [ -L "$entry" ]; then
        target="$(readlink "$entry")"
        rm -f "$entry"
        cp "$target" "$entry"
    fi
done

# Подписи базы также должны быть доступны под короткими именами .db.sig/.files.sig.
for pair in \
    "$REPO_NAME.db.tar.gz.sig:$REPO_NAME.db.sig" \
    "$REPO_NAME.files.tar.gz.sig:$REPO_NAME.files.sig"
do
    src_sig="${pair%%:*}"
    dst_sig="${pair##*:}"
    if [ -f "$src_sig" ] && [ ! -e "$dst_sig" ]; then
        cp "$src_sig" "$dst_sig"
    fi
done

echo "Готово: $OUT_ARCH"
