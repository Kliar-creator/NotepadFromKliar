#!/bin/sh
# Создаёт и подписывает репозиторий XBPS.
# Использование: build-xbps.sh <каталог с .xbps> <каталог репозитория> <RSA-ключ.pem>
set -eu

SRC="${1:?не указан каталог с .xbps}"
OUT="${2:?не указан каталог репозитория}"
KEY="${3:?не указан путь к приватному ключу}"

if ! command -v xbps-rindex >/dev/null 2>&1; then
    echo "Ошибка: не найдена команда xbps-rindex." >&2
    exit 1
fi

set -- "$SRC"/*.xbps
if [ ! -e "$1" ]; then
    echo "Ошибка: в $SRC нет .xbps-файлов." >&2
    exit 1
fi

rm -rf "$OUT"
mkdir -p "$OUT"
for pkg in "$@"; do
    cp "$pkg" "$OUT/"
done
OUT="$(cd "$OUT" && pwd)"

xbps-rindex -a "$OUT"/*.xbps
xbps-rindex --privkey "$KEY" \
    --signedby "Notepad from Kliar <284760659+Kliar-creator@users.noreply.github.com>" \
    --sign "$OUT"
xbps-rindex --privkey "$KEY" --sign-pkg "$OUT"/*.xbps

echo "Готово: $OUT"
