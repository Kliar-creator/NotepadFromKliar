# Notepad from Kliar

<p align="center">
  <img src="assets/icons/256x256.png" width="160" alt="Логотип Notepad from Kliar">
</p>

<p align="center">
  Простой текстовый редактор для Linux в духе классического Windows Notepad.<br>
  Написан на Rust с использованием GTK 4, интерфейс на русском языке.
</p>

<p align="center">
  <a href="https://github.com/Kliar-creator/NotepadFromKliar/actions/workflows/ci.yml"><img src="https://github.com/Kliar-creator/NotepadFromKliar/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/Kliar-creator/NotepadFromKliar/releases/latest"><img src="https://img.shields.io/github/v/release/Kliar-creator/NotepadFromKliar" alt="Release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="MIT"></a>
</p>

## Возможности

- Открытие и сохранение текстовых файлов; несколько окон в одном процессе.
- Двойной клик по текстовому файлу в файловом менеджере открывает его в Notepad from Kliar.
- Пункт **«Открыть в Notepad from Kliar»** в контекстном меню KDE Dolphin (и в подменю «Открыть с помощью» других файловых менеджеров).
- Поиск и замена с учётом регистра, переход по совпадениям, счётчик найденного.
- Отмена и повтор действий, вырезание/копирование/вставка, удаление, выделение всего текста.
- Вставка текущих даты и времени по `F5`.
- Прокрутка текста колесом мыши и тачпадом; горизонтальная прокрутка — `Shift` + колесо.
- Масштабирование текста (50–300 %), перенос по словам, полноэкранный режим, строка состояния.
- Тонкая строка заголовка с логотипом слева и кнопками свернуть, развернуть и закрыть.
- Проверка несохранённых изменений при закрытии окна.
- Поддержка кодировок: UTF-8, UTF-8 с BOM, UTF-16 LE, UTF-16 BE, Windows-1251.
- Поддержка концов строк: Unix (LF), Windows (CRLF), Mac (CR).
- Подсветка синтаксиса кода и конфигурационных файлов: Rust, C/C++, Python,
  JavaScript/TypeScript, Go, Java, PHP, HTML/XML, CSS, SQL, Shell, Batch,
  PowerShell, TeX, Markdown, reStructuredText, JSON, TOML, YAML, INI/conf,
  Makefile и другие. Язык определяется по имени и расширению файла, текущий
  язык показывается в строке состояния; подсветку можно отключить в меню
  «Вид → Подсветка синтаксиса».
- Защита от случайного открытия двоичных файлов и файлов больше 64 МБ.

## Установка

Пакеты для APT, pacman и XBPS публикуются в собственных подписанных
репозиториях: <https://kliar-creator.github.io/NotepadFromKliar/>.
Репозитории APT и pacman подписаны общим GPG-ключом
[key.gpg](https://kliar-creator.github.io/NotepadFromKliar/key.gpg)
с отпечатком `D42F337FBB2EE541DC24D83CA6814869557DE153`; репозиторий XBPS
подписан RSA-ключом, который `xbps-install` импортирует при первом обращении.

### APT (Debian, Ubuntu и производные)

```bash
sudo install -d /etc/apt/keyrings
curl -fsSL https://kliar-creator.github.io/NotepadFromKliar/key.gpg | sudo tee /etc/apt/keyrings/notepad-from-kliar.gpg >/dev/null
echo "deb [signed-by=/etc/apt/keyrings/notepad-from-kliar.gpg] https://kliar-creator.github.io/NotepadFromKliar/apt stable main" | sudo tee /etc/apt/sources.list.d/notepad-from-kliar.list >/dev/null
sudo apt update
sudo apt install notepad-from-kliar
```

APT сам установит зависимость `libgtk-4-1` (нужна версия 4.10 или новее —
например, Ubuntu 24.04+, Debian 13+ и производные). Удаление:

```bash
sudo apt remove notepad-from-kliar
```

Если не хочется подключать репозиторий, `.deb`-пакет можно скачать со
[страницы релизов](https://github.com/Kliar-creator/NotepadFromKliar/releases/latest)
и установить командой `sudo apt install ./notepad-from-kliar_*.deb`.

Собрать пакет самостоятельно:

```bash
git clone https://github.com/Kliar-creator/NotepadFromKliar.git
cd NotepadFromKliar
sudo apt install dpkg-dev desktop-file-utils libgtk-4-dev
./packaging/build-deb.sh
sudo apt install ./dist/notepad-from-kliar_*.deb
```

### pacman (Arch Linux)

```bash
curl -fsSL https://kliar-creator.github.io/NotepadFromKliar/key.gpg -o /tmp/notepad-from-kliar.gpg
sudo pacman-key --add /tmp/notepad-from-kliar.gpg
sudo pacman-key --lsign-key D42F337FBB2EE541DC24D83CA6814869557DE153
sudo tee -a /etc/pacman.conf >/dev/null <<'EOF'

[notepad-from-kliar]
SigLevel = Required DatabaseOptional
Server = https://kliar-creator.github.io/NotepadFromKliar/arch/$arch
EOF
sudo pacman -Syu notepad-from-kliar
```

Удаление:

```bash
sudo pacman -Rns notepad-from-kliar
```

Если не хочется подключать репозиторий, `.pkg.tar.zst` можно скачать со
страницы релизов и установить через `sudo pacman -U ./notepad-from-kliar-*.pkg.tar.zst`.
Альтернатива — собрать пакет из `PKGBUILD` (потребуется `base-devel` и `git`):

```bash
git clone https://github.com/Kliar-creator/NotepadFromKliar.git
cd NotepadFromKliar/packaging/arch
makepkg -si
```

`makepkg -si` установит зависимости и сам пакет через `pacman`.

### Gentoo (Portage)

В репозитории есть готовый ebuild:
`packaging/gentoo/notepad-from-kliar-1.1.2.ebuild`. Его можно установить
через локальный overlay.

1. Создайте overlay и скачайте в него ebuild:

```bash
TAG=v1.1.2
VERSION=${TAG#v}
sudo mkdir -p /var/db/repos/local/{app-editors/notepad-from-kliar,profiles,metadata}
sudo curl -fL -o \
    "/var/db/repos/local/app-editors/notepad-from-kliar/notepad-from-kliar-${VERSION}.ebuild" \
    "https://raw.githubusercontent.com/Kliar-creator/NotepadFromKliar/${TAG}/packaging/gentoo/notepad-from-kliar-${VERSION}.ebuild"
sudo sh -c 'echo local > /var/db/repos/local/profiles/repo_name'
sudo sh -c 'echo "masters = gentoo" > /var/db/repos/local/metadata/layout.conf'
```

2. Подключите overlay в Portage:

```bash
sudo tee /etc/portage/repos.conf/local.conf >/dev/null <<'PORTAGE_EOF'
[local]
location = /var/db/repos/local
masters = gentoo
auto-sync = no
PORTAGE_EOF
```

3. Разрешите тестовый keyword для архитектуры системы:

```bash
sudo mkdir -p /etc/portage/package.accept_keywords
ARCH="$(portageq envvar ARCH)"
echo "app-editors/notepad-from-kliar ~${ARCH}" | \
    sudo tee /etc/portage/package.accept_keywords/notepad-from-kliar >/dev/null
```

4. Создайте `Manifest` (Portage скачает исходный код и зависимости с crates.io)
   и установите:

```bash
TAG=v1.1.2
VERSION=${TAG#v}
sudo sh -c "cd /var/db/repos/local/app-editors/notepad-from-kliar && \
    ebuild notepad-from-kliar-${VERSION}.ebuild manifest"
sudo emerge --ask app-editors/notepad-from-kliar
```

Ebuild собирает release-бинарник и устанавливает его в `/usr/bin`, иконки,
`.desktop`, лицензию, документацию и сервисное меню KDE. Зависимости:
`>=gui-libs/gtk-4.10:4`, `x11-misc/xdg-utils`,
`x11-themes/hicolor-icon-theme`; для сборки — Rust 1.92+
(`dev-lang/rust`) и `virtual/pkgconfig`. Удаление:

```bash
sudo emerge --unmerge app-editors/notepad-from-kliar
```

Если overlay не нужен, установите зависимости и соберите приложение
пользовательской установкой:

```bash
sudo emerge --ask dev-lang/rust gui-libs/gtk:4 x11-misc/xdg-utils virtual/pkgconfig
git clone https://github.com/Kliar-creator/NotepadFromKliar.git
cd NotepadFromKliar
./install.sh
```

### XBPS (Void Linux)

```bash
sudo tee /etc/xbps.d/notepad-from-kliar.conf >/dev/null <<'EOF'
repository=https://kliar-creator.github.io/NotepadFromKliar/xbps
EOF
sudo xbps-install -Sy notepad-from-kliar
```

При первом обращении XBPS попросит импортировать RSA-ключ репозитория —
подтвердите импорт, ответив `Y`. `xbps-install` сам установит зависимости
`gtk4` (нужна версия 4.10 или новее), `hicolor-icon-theme` и
`desktop-file-utils`. Удаление:

```bash
sudo xbps-remove notepad-from-kliar
```

Если не хочется подключать репозиторий, `.xbps`-пакет можно скачать со
страницы релизов и установить через локальный репозиторий:

```bash
TAG=v1.1.2
VERSION=${TAG#v}
ARCH=x86_64
mkdir -p "$HOME/xbps-local"
curl -fL -o "$HOME/xbps-local/notepad-from-kliar-${VERSION}_1.${ARCH}.xbps" \
    "https://github.com/Kliar-creator/NotepadFromKliar/releases/download/${TAG}/notepad-from-kliar-${VERSION}_1.${ARCH}.xbps"
xbps-rindex -a "$HOME/xbps-local/notepad-from-kliar-${VERSION}_1.${ARCH}.xbps"
sudo xbps-install -R "$HOME/xbps-local" notepad-from-kliar
```

Собрать пакет через шаблон `xbps-src`:

```bash
git clone https://github.com/Kliar-creator/NotepadFromKliar.git
git clone https://github.com/void-linux/void-packages.git
cd void-packages
./bootstrap.sh
mkdir -p srcpkgs/notepad-from-kliar
cp ../NotepadFromKliar/packaging/void/template srcpkgs/notepad-from-kliar/template
./xbps-src pkg notepad-from-kliar
sudo xbps-install --repository=hostdir/binpkgs notepad-from-kliar
```

Для сборки пакета без `xbps-src` склонируйте репозиторий и установите
зависимости:

```bash
git clone https://github.com/Kliar-creator/NotepadFromKliar.git
cd NotepadFromKliar
sudo xbps-install -S rust cargo gtk4-devel pkg-config desktop-file-utils
./packaging/build-xbps.sh
```

Скрипт соберёт `.xbps` в каталоге `dist/`; установить его можно через
локальный репозиторий:

```bash
mkdir -p "$HOME/xbps-local"
cp dist/notepad-from-kliar-*.xbps "$HOME/xbps-local/"
xbps-rindex -a "$HOME/xbps-local"/notepad-from-kliar-*.xbps
sudo xbps-install -R "$HOME/xbps-local" notepad-from-kliar
```

### Установка без root (текущий пользователь)

Если не хочется использовать системный пакетный менеджер, можно установить
приложение в домашний каталог:

```bash
git clone https://github.com/Kliar-creator/NotepadFromKliar.git
cd NotepadFromKliar
./install.sh
```

Скрипт собирает release-версию (`cargo build --release --locked`) и устанавливает:

| Что | Куда |
| --- | --- |
| Бинарник `notepad-from-kliar` | `~/.local/bin/notepad-from-kliar` |
| Ярлык приложения | `~/.local/share/applications/io.github.kliar.NotepadFromKliar.desktop` |
| Иконки | `~/.local/share/icons/hicolor/<размер>x<размер>/apps/io.github.kliar.NotepadFromKliar.png` (16–512 px) |
| Сервисное меню KDE | `~/.local/share/kio/servicemenus/open-in-notepad-from-kliar.desktop` |

Каталоги можно переопределить стандартными переменными `XDG_BIN_HOME`,
`XDG_DATA_HOME`, `XDG_CONFIG_HOME`. Удаление:

```bash
./uninstall.sh
```

Скрипт удаляет установленные файлы и вычищает записи Notepad from Kliar
из `~/.config/mimeapps.list`, после чего обновляет кэши рабочего стола.

### Ассоциации файлов

При установке через `./install.sh` обработчиком по умолчанию (двойной клик
открывает в Notepad from Kliar) назначаются типы:

`text/plain`, `text/markdown`, `text/csv`, `text/tab-separated-values`,
`text/x-log`, `text/x-nfo`, `text/x-rst`, `text/vtt`, `application/x-subrip`,
`application/json`, `application/xml`, `application/yaml`, `application/toml`.

Системные пакеты APT, pacman, ebuild Gentoo и XBPS Void не меняют
обработчики по умолчанию принудительно (это делает только `./install.sh`).
Чтобы назначить их вручную, выберите Notepad from Kliar в диалоге
«Открыть с помощью» или выполните, например:

```bash
xdg-mime default io.github.kliar.NotepadFromKliar.desktop text/plain
```

Для остальных текстовых и программных типов (HTML, CSS, JavaScript,
TypeScript, Python, Rust, C/C++, Java, shell, patch, Go, PHP, BAT, PowerShell,
SQL, TeX) приложение добавлено в `MimeType` ярлыка и сервисного меню: они
доступны через «Открыть с помощью» и контекстное меню, но по умолчанию
не перехватываются.

В KDE Dolphin команда находится в контекстном меню файла в разделе
**Действия → Открыть в Notepad from Kliar**. Если меню не появилось сразу,
обновите кэш KDE:

```bash
kbuildsycoca6 --noincremental
```

## Сочетания клавиш

| Действие | Клавиши |
| --- | --- |
| Новое окно | `Ctrl+N` |
| Открыть… | `Ctrl+O` |
| Сохранить | `Ctrl+S` |
| Сохранить как… | `Ctrl+Shift+S` |
| Закрыть окно | `Ctrl+W` или `Ctrl+Q` |
| Отменить | `Ctrl+Z` |
| Повторить | `Ctrl+Y` или `Ctrl+Shift+Z` |
| Вырезать / Копировать / Вставить | `Ctrl+X` / `Ctrl+C` / `Ctrl+V` |
| Выделить всё | `Ctrl+A` |
| Найти… | `Ctrl+F` |
| Заменить… | `Ctrl+H` |
| Найти далее | `F3` (в панели поиска `Shift+F3` — назад) |
| Вставить дату и время | `F5` |
| Прокрутка текста | колесо мыши / тачпад; горизонтально — `Shift` + колесо |
| Увеличить / уменьшить масштаб | `Ctrl++` / `Ctrl+-`, а также `Ctrl` + колесо мыши |
| Обычный масштаб | `Ctrl+0` |
| Полноэкранный режим | `F11` |

В открытой панели поиска: `Enter` — следующее совпадение, `Shift+Enter` — предыдущее,
`F3` / `Shift+F3` — переход между совпадениями, `Esc` — закрыть панель и вернуть
выделение в редактор. В поле замены `Enter` заменяет текущее совпадение.

## Кодировки и концы строк

При открытии файла кодировка определяется автоматически:

- UTF-8 (с BOM и без), UTF-16 LE/BE по BOM;
- если файл не является корректным UTF-8, используется Windows-1251.

Обнаруженные кодировка и стиль концов строк запоминаются и применяются при
сохранении. Изменить их вручную можно в меню **Формат → Кодировка** и
**Формат → Концы строк**. Внутри редактора текст всегда хранится в UTF-8
с переводами строк `\n`.

## Подсветка синтаксиса

Язык определяется автоматически по расширению или имени файла; для нового
файла — по расширению, указанному при сохранении. Текущий язык отображается
в строке состояния. Поддерживаются:

- код: Rust, C, C++, Python, JavaScript, TypeScript, Go, Java, PHP, SQL,
  Shell, Batch, PowerShell;
- разметка и стили: HTML, XML/SVG, CSS/SCSS/LESS, Markdown, reStructuredText,
  TeX;
- конфигурации: JSON, TOML, YAML, INI/CFG/CONF/desktop/properties, Makefile.

Подсветка обновляется по мере ввода и не попадает в историю отмены.
Отключить её можно в меню **Вид → Подсветка синтаксиса**. Файлы размером
больше 2 МБ не подсвечиваются, чтобы редактор оставался отзывчивым.
Цвета подбираются под светлую или тёмную тему.

## Сборка из исходников

Требования:

- Rust 1.92+ и Cargo;
- библиотеки разработки GTK 4 (не ниже 4.10): `gtk4-devel` в Fedora/openSUSE
  и Void Linux, `gtk4` в Arch Linux, `libgtk-4-dev` в Debian/Ubuntu,
  `gui-libs/gtk:4` в Gentoo Linux;
- для интеграции с рабочим столом: `xdg-utils`, `desktop-file-utils`, `kbuildsycoca6` (KDE).

```bash
cargo build --release --locked
./target/release/notepad-from-kliar
```

Проверка форматирования, линтера и тестов:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
```

## Структура проекта

```
src/
  main.rs      — запуск приложения, обработка аргументов и открытие файлов
  window.rs    — окно, меню, действия, поиск/замена, диалоги, статусная строка
  document.rs  — чтение/запись файлов, кодировки и концы строк (+ тесты)
  syntax.rs    — определение языка и подсветка синтаксиса (+ тесты)
  input.rs     — однострочные поля ввода для панели поиска/замены
  menu.rs      — модель меню приложения
  style.rs     — таблица стилей GTK и масштабирование шрифта
assets/        — шаблоны .desktop, сервисное меню KDE и иконки (PNG 16–512 px)
packaging/
  build-deb.sh — сборка .deb для APT
  build-xbps.sh — сборка .xbps для Void Linux (XBPS)
  arch/PKGBUILD — пакет для Arch Linux (pacman/makepkg)
  gentoo/notepad-from-kliar-1.1.2.ebuild — ebuild для Gentoo (Portage)
  void/template — шаблон для xbps-src (Void Linux)
  repo/        — сборка подписанных репозиториев APT, pacman и XBPS
.github/workflows/ — CI, публикация релизов и обновление репозиториев
install.sh     — установка для текущего пользователя
uninstall.sh   — удаление пользовательской установки
CHANGELOG.md   — история изменений
```

## Запуск из терминала

```bash
notepad-from-kliar [файл ...]
notepad-from-kliar --version
```

## Лицензия

MIT. См. [LICENSE](LICENSE).
