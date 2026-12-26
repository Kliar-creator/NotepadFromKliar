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
- Проверка несохранённых изменений при закрытии окна.
- Поддержка кодировок: UTF-8, UTF-8 с BOM, UTF-16 LE, UTF-16 BE, Windows-1251.
- Поддержка концов строк: Unix (LF), Windows (CRLF), Mac (CR).
- Защита от случайного открытия двоичных файлов и файлов больше 64 МБ.

## Установка

### APT (Debian, Ubuntu и производные)

Готовый `.deb`-пакет прикрепляется к каждому
[релизу на GitHub](https://github.com/Kliar-creator/NotepadFromKliar/releases/latest).
Скачайте файл `notepad-from-kliar_<версия>_amd64.deb` и установите его через APT:

```bash
sudo apt install ./notepad-from-kliar_1.0.0_amd64.deb
```

APT сам установит зависимость `libgtk-4-1` (нужна версия 4.10 или новее —
например, Ubuntu 24.04+, Debian 13+ и производные). Удаление:

```bash
sudo apt remove notepad-from-kliar
```

Собрать пакет самостоятельно:

```bash
sudo apt install dpkg-dev desktop-file-utils libgtk-4-dev
./packaging/build-deb.sh
sudo apt install ./dist/notepad-from-kliar_*.deb
```

### pacman (Arch Linux)

Готовый пакет `.pkg.tar.zst` также прикрепляется к релизу на GitHub:

```bash
sudo pacman -U ./notepad-from-kliar-1.0.0-1-x86_64.pkg.tar.zst
```

Или установите из `PKGBUILD` (потребуется `base-devel` и `git`):

```bash
git clone https://github.com/Kliar-creator/NotepadFromKliar.git
cd NotepadFromKliar/packaging/arch
makepkg -si
```

`makepkg -si` установит зависимости и сам пакет через `pacman`. Удаление:

```bash
sudo pacman -Rns notepad-from-kliar
```

### Gentoo (Portage)

В репозитории есть готовый ebuild:
`packaging/gentoo/notepad-from-kliar-1.0.0.ebuild`. Его можно установить
через локальный overlay.

1. Создайте overlay и скопируйте ebuild:

```bash
sudo mkdir -p /var/db/repos/local/{app-editors/notepad-from-kliar,profiles,metadata}
sudo cp packaging/gentoo/notepad-from-kliar-1.0.0.ebuild \
    /var/db/repos/local/app-editors/notepad-from-kliar/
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

3. Разрешите тестовый keyword (ebuild помечен `~amd64` и `~arm64`):

```bash
sudo mkdir -p /etc/portage/package.accept_keywords
echo 'app-editors/notepad-from-kliar ~amd64' | \
    sudo tee /etc/portage/package.accept_keywords/notepad-from-kliar
```

Для `arm64` замените `~amd64` на `~arm64`.

4. Создайте `Manifest` (Portage скачает исходный код и зависимости с crates.io)
   и установите:

```bash
sudo sh -c 'cd /var/db/repos/local/app-editors/notepad-from-kliar && \
    ebuild notepad-from-kliar-1.0.0.ebuild manifest'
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

### Установка без root (текущий пользователь)

Если не хочется использовать системный пакетный менеджер, можно установить
приложение в домашний каталог:

```bash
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

Системные пакеты APT, pacman и ebuild Gentoo не меняют обработчики
по умолчанию принудительно (это делает только `./install.sh`).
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

## Сборка из исходников

Требования:

- Rust 1.92+ и Cargo;
- библиотеки разработки GTK 4 (не ниже 4.10): `gtk4-devel` в Fedora/openSUSE,
  `gtk4` в Arch Linux, `libgtk-4-dev` в Debian/Ubuntu, `gui-libs/gtk:4`
  в Gentoo Linux;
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

## Публикация релиза

В репозитории настроены GitHub Actions:

- `.github/workflows/ci.yml` — форматирование, Clippy, тесты, сборка release
  и проверка `.deb` при каждом push в `main` и pull request;
- `.github/workflows/release.yml` — при push тега вида `v1.0.0` собирает
  `.deb`, `.pkg.tar.zst` для Arch Linux, tar.gz с бинарником и `SHA256SUMS`,
  затем создаёт GitHub Release и прикрепляет к нему артефакты.

Порядок выпуска новой версии:

1. Обновите версию в `Cargo.toml`, `packaging/arch/PKGBUILD` и `CHANGELOG.md`.
   Для Gentoo переименуйте ebuild в `packaging/gentoo/notepad-from-kliar-<версия>.ebuild`
   и обновите в нём `CRATES` по `Cargo.lock` (при изменении зависимостей).
2. Убедитесь, что `cargo test --locked` и `cargo clippy --all-targets -- -D warnings` проходят.
3. Создайте и отправьте тег:

```bash
git tag v1.0.0
git push origin main v1.0.0
```

После этого workflow `Release` автоматически опубликует пакеты в разделе
Releases. Для локальной проверки `.deb` используйте `./packaging/build-deb.sh`,
для Arch — `makepkg` в каталоге `packaging/arch`.

## Структура проекта

```
src/
  main.rs      — запуск приложения, обработка аргументов и открытие файлов
  window.rs    — окно, меню, действия, поиск/замена, диалоги, статусная строка
  document.rs  — чтение/запись файлов, кодировки и концы строк (+ тесты)
  input.rs     — однострочные поля ввода для панели поиска/замены
  menu.rs      — модель меню приложения
  style.rs     — таблица стилей GTK и масштабирование шрифта
assets/        — шаблоны .desktop, сервисное меню KDE и иконки (PNG 16–512 px)
packaging/
  build-deb.sh — сборка .deb для APT
  arch/PKGBUILD — пакет для Arch Linux (pacman/makepkg)
  gentoo/notepad-from-kliar-1.0.0.ebuild — ebuild для Gentoo (Portage)
.github/workflows/ — CI и автоматическая публикация релизов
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
