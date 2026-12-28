#!/usr/bin/env bash
# Собирает и подписывает APT-репозиторий из .deb-файлов.
# Использование: build-apt.sh <каталог с .deb> <каталог репозитория>
# Требует dpkg-scanpackages, apt-ftparchive, gpg и импортированный секретный ключ.
set -euo pipefail

SRC="${1:?не указан каталог с .deb}"
OUT="${2:?не указан каталог репозитория}"
ARCH="${APT_ARCH:-amd64}"
COMPONENT="${APT_COMPONENT:-main}"
SUITE="${APT_SUITE:-stable}"

shopt -s nullglob
DEBS=("$SRC"/*.deb)
shopt -u nullglob
if [ "${#DEBS[@]}" -eq 0 ]; then
    echo "Ошибка: в $SRC нет .deb-файлов." >&2
    exit 1
fi
for tool in dpkg-deb dpkg-scanpackages apt-ftparchive gpg; do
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

rm -rf "$OUT"
mkdir -p "$OUT/pool/$COMPONENT"
for deb in "${DEBS[@]}"; do
    package="$(dpkg-deb -f "$deb" Package)"
    if [ -z "$package" ]; then
        echo "Ошибка: не удалось определить имя пакета в $deb." >&2
        exit 1
    fi
    pool_dir="$OUT/pool/$COMPONENT/${package:0:1}/$package"
    mkdir -p "$pool_dir"
    cp "$deb" "$pool_dir/"
done

PACKAGES_DIR="$OUT/dists/$SUITE/$COMPONENT/binary-$ARCH"
mkdir -p "$PACKAGES_DIR"
(
    cd "$OUT"
    dpkg-scanpackages --multiversion "pool/$COMPONENT" /dev/null \
        > "dists/$SUITE/$COMPONENT/binary-$ARCH/Packages"
)
gzip -9n -c "$PACKAGES_DIR/Packages" > "$PACKAGES_DIR/Packages.gz"
xz -9 -c "$PACKAGES_DIR/Packages" > "$PACKAGES_DIR/Packages.xz"

TMP_RELEASE="$(mktemp)"
trap 'rm -f "$TMP_RELEASE"' EXIT
(
    cd "$OUT/dists/$SUITE"
    apt-ftparchive \
        -o APT::FTPArchive::Release::Origin="Notepad from Kliar" \
        -o APT::FTPArchive::Release::Label="Notepad from Kliar" \
        -o APT::FTPArchive::Release::Suite="$SUITE" \
        -o APT::FTPArchive::Release::Codename="$SUITE" \
        -o APT::FTPArchive::Release::Architectures="$ARCH" \
        -o APT::FTPArchive::Release::Components="$COMPONENT" \
        release . > "$TMP_RELEASE"
)
mv "$TMP_RELEASE" "$OUT/dists/$SUITE/Release"
gpg --batch --yes --local-user "$KEY_ID" \
    --clearsign --output "$OUT/dists/$SUITE/InRelease" "$OUT/dists/$SUITE/Release"
gpg --batch --yes --local-user "$KEY_ID" \
    --armor --detach-sign --output "$OUT/dists/$SUITE/Release.gpg" "$OUT/dists/$SUITE/Release"

echo "Готово: $OUT"
