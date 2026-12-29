//! Оформление приложения: небольшая таблица стилей GTK и масштабирование шрифта.

use gtk::gdk;

pub const DEFAULT_ZOOM: i32 = 100;
pub const MIN_ZOOM: i32 = 50;
pub const MAX_ZOOM: i32 = 300;
pub const ZOOM_STEP: i32 = 10;

/// Базовый размер шрифта редактора при масштабе 100 %.
const BASE_FONT_PX: f64 = 14.0;

/// Регистрирует общую таблицу стилей для дисплея по умолчанию.
pub fn install() {
    let display = gdk::Display::default().expect("GTK: не удалось получить дисплей");
    let provider = gtk::CssProvider::new();
    provider.load_from_data(&stylesheet());
    gtk::style_context_add_provider_for_display(
        &display,
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
}

/// Формирует CSS: статические правила и правила для каждого шага масштаба.
pub fn stylesheet() -> String {
    let mut css = String::from(
        r#"
/* Заголовок окна */
headerbar.nfk-header {
    min-height: 30px;
    padding: 0 4px 0 8px;
    border-bottom: 1px solid alpha(currentColor, 0.10);
}

.nfk-logo {
    margin-right: 4px;
}

.nfk-title {
    font-weight: 700;
    font-size: 0.92em;
}

.nfk-window-controls {
    margin-left: 4px;
}

.nfk-window-control {
    min-height: 24px;
    min-width: 24px;
    padding: 0 7px;
    margin: 0 1px;
    border: none;
    border-radius: 5px;
    background: transparent;
    box-shadow: none;
    font-weight: 700;
    font-size: 0.95em;
}

.nfk-window-control:hover {
    background-color: alpha(currentColor, 0.12);
}

.nfk-window-control:active {
    background-color: alpha(currentColor, 0.22);
}

.nfk-window-close:hover {
    background-color: #d13b3b;
    color: #ffffff;
}

.nfk-window-close:active {
    background-color: #ad2a2a;
    color: #ffffff;
}

/* Строка меню */
.nfk-menubar {
    padding: 2px 6px;
    min-height: 30px;
}

/* Панель поиска и замены */
.nfk-findbar {
    padding: 8px 12px 8px 12px;
}

.nfk-search-status {
    font-size: 0.9em;
    opacity: 0.72;
}

/* Поля ввода на панели поиска и замены (PlainEntry) */
.nfk-input {
    min-height: 32px;
    padding: 0 8px;
    border-radius: 6px;
    border: 1px solid alpha(currentColor, 0.20);
    background-color: alpha(currentColor, 0.05);
}

.nfk-input:hover {
    background-color: alpha(currentColor, 0.08);
}

.nfk-input-focused {
    border-color: alpha(currentColor, 0.55);
    background-color: alpha(currentColor, 0.08);
}

.nfk-input textview,
.nfk-input text {
    background-color: transparent;
    color: inherit;
}

.nfk-input text selection {
    background-color: alpha(currentColor, 0.25);
    color: inherit;
}

.nfk-input-placeholder {
    opacity: 0.55;
}

/* Строка состояния */
.nfk-status {
    padding: 4px 12px 5px 12px;
    font-size: 0.88em;
}

.nfk-status-position {
    font-weight: 600;
}

.nfk-status-muted {
    opacity: 0.72;
}

/* Текстовое поле */
.nfk-editor {
    font-family: "Cascadia Mono", "Cascadia Code", "JetBrains Mono", "Noto Sans Mono", "Hack", "DejaVu Sans Mono", monospace;
}
"#,
    );

    let mut zoom = MIN_ZOOM;
    while zoom <= MAX_ZOOM {
        let pixels = BASE_FONT_PX * f64::from(zoom) / f64::from(DEFAULT_ZOOM);
        css.push_str(&format!(
            ".nfk-editor.nfk-zoom-{zoom} {{ font-size: {pixels:.2}px; }}\n"
        ));
        zoom += ZOOM_STEP;
    }

    css
}

/// CSS-класс для указанного масштаба (например, `nfk-zoom-100`).
pub fn zoom_class(zoom: i32) -> String {
    format!("nfk-zoom-{zoom}")
}
