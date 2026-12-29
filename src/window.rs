//! Окно блокнота: интерфейс, команды меню, поиск/замена и работа с файлами.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use gtk::gdk;
use gtk::gio;
use gtk::glib;
use gtk::glib::prelude::ToVariant;
use gtk::prelude::*;

use crate::document::{self, LoadError, NewlineStyle, TextEncoding};
use crate::input::{PlainEntry, PrimarySelectionGuard};
use crate::menu;
use crate::style::{self, DEFAULT_ZOOM, MAX_ZOOM, MIN_ZOOM, ZOOM_STEP};
use crate::syntax::{self, Language};
use crate::{APP_ICON, APP_NAME, APP_VERSION};

type SavedCallback = Box<dyn FnOnce(&Rc<WindowState>, bool)>;

const UNTITLED_NAME: &str = "Безымянный";

/// Расширения, которые показываются в фильтре «Текстовые файлы».
const TEXT_PATTERNS: &[&str] = &[
    "*.txt",
    "*.text",
    "*.md",
    "*.markdown",
    "*.csv",
    "*.tsv",
    "*.log",
    "*.json",
    "*.xml",
    "*.yaml",
    "*.yml",
    "*.toml",
    "*.ini",
    "*.cfg",
    "*.conf",
    "*.rst",
    "*.tex",
    "*.nfo",
    "*.srt",
    "*.vtt",
    "*.html",
    "*.htm",
    "*.css",
    "*.js",
    "*.mjs",
    "*.cjs",
    "*.jsx",
    "*.ts",
    "*.tsx",
    "*.rs",
    "*.c",
    "*.h",
    "*.cpp",
    "*.cxx",
    "*.cc",
    "*.hpp",
    "*.hxx",
    "*.py",
    "*.java",
    "*.go",
    "*.php",
    "*.sh",
    "*.bash",
    "*.zsh",
    "*.ps1",
    "*.bat",
    "*.cmd",
    "*.sql",
    "*.jsonc",
    "*.scss",
    "*.sass",
    "*.less",
    "*.svg",
    "*.properties",
    "*.desktop",
    "*.service",
    "*.mk",
];

struct DocumentMeta {
    path: Option<PathBuf>,
    encoding: TextEncoding,
    newline: NewlineStyle,
    saved_encoding: TextEncoding,
    saved_newline: NewlineStyle,
}

struct SyntaxState {
    language: Cell<Option<Language>>,
    enabled: Cell<bool>,
    scheduled: Cell<bool>,
}

impl SyntaxState {
    fn new() -> Self {
        Self {
            language: Cell::new(None),
            enabled: Cell::new(true),
            scheduled: Cell::new(false),
        }
    }
}

pub struct WindowState {
    // Ссылки на виджеты нужны для обновления интерфейса. Окно хранится слабо,
    // а все постоянные обработчики сигналов — через Weak<WindowState>, чтобы
    // не создавать циклических ссылок.
    app: glib::WeakRef<gtk::Application>,
    window: glib::WeakRef<gtk::ApplicationWindow>,

    buffer: gtk::TextBuffer,
    text_view: gtk::TextView,
    scrolled: gtk::ScrolledWindow,
    editor_primary_guard: PrimarySelectionGuard,
    title_label: gtk::Label,

    status_wrap: gtk::Box,
    status_position: gtk::Label,
    status_chars: gtk::Label,
    status_language: gtk::Label,
    status_zoom: gtk::Label,
    status_newline: gtk::Label,
    status_encoding: gtk::Label,

    find_revealer: gtk::Revealer,
    replace_revealer: gtk::Revealer,
    find_entry: PlainEntry,
    replace_entry: PlainEntry,
    match_case_button: gtk::ToggleButton,
    find_status: gtk::Label,
    prev_button: gtk::Button,
    next_button: gtk::Button,
    close_find_button: gtk::Button,
    replace_one_button: gtk::Button,
    replace_all_button: gtk::Button,

    doc: RefCell<DocumentMeta>,
    syntax: SyntaxState,
    zoom: Cell<i32>,
    dialog_open: Cell<bool>,
    allow_close: Cell<bool>,
    /// Текущее совпадение поиска (начало, конец). Нужно хранить отдельно от
    /// выделения в GtkTextBuffer: когда фокус в поле поиска, буфер не отдаёт
    /// выделение через selection_bounds().
    find_anchor: Cell<Option<(i32, i32)>>,
    /// Подавляет автоматический пересчёт статуса поиска при массовой замене,
    /// чтобы оставить надпись «Заменено: N».
    suppress_find_refresh: Cell<bool>,
}

/// Новое значение прокрутки после одного события колеса/тачпада.
/// Для колеса шаг зависит от размера видимой области, для тачпада
/// используется множитель гладкой прокрутки GTK.
fn scroll_target_value(
    current: f64,
    lower: f64,
    upper: f64,
    page_size: f64,
    delta: f64,
    unit: gdk::ScrollUnit,
) -> f64 {
    let step = match unit {
        gdk::ScrollUnit::Wheel => page_size.powf(2.0 / 3.0).max(24.0),
        _ => 2.5,
    };
    let max_value = (upper - page_size).max(lower);
    (current + delta * step).clamp(lower, max_value)
}

/// Кнопка управления окном в собственной строке заголовка.
fn window_control_button(label: &str, tooltip: &str) -> gtk::Button {
    let button = gtk::Button::with_label(label);
    button.add_css_class("nfk-window-control");
    button.set_tooltip_text(Some(tooltip));
    button.set_focus_on_click(false);
    button.set_valign(gtk::Align::Center);
    button
}

/// Создаёт окно блокнота. Если передан `initial`, открывает этот файл
/// (или готовит новый документ с таким путём, если файла ещё нет).
pub fn create(app: &gtk::Application, initial: Option<gio::File>) -> Rc<WindowState> {
    let initial_title = format!("{UNTITLED_NAME} — {APP_NAME}");
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title(&initial_title)
        .default_width(940)
        .default_height(660)
        .icon_name(APP_ICON)
        .build();
    window.set_size_request(420, 280);
    window.add_css_class("nfk-window");

    // --- Заголовок окна -------------------------------------------------
    let header = gtk::HeaderBar::new();
    header.add_css_class("nfk-header");
    header.set_show_title_buttons(false);

    let logo = gtk::Image::from_icon_name(APP_ICON);
    logo.set_pixel_size(18);
    logo.add_css_class("nfk-logo");
    logo.set_tooltip_text(Some(APP_NAME));
    logo.set_valign(gtk::Align::Center);
    header.pack_start(&logo);

    let title_label = gtk::Label::new(Some(&initial_title));
    title_label.add_css_class("nfk-title");
    title_label.set_ellipsize(gtk::pango::EllipsizeMode::End);
    title_label.set_single_line_mode(true);
    title_label.set_max_width_chars(72);
    header.set_title_widget(Some(&title_label));

    let minimize_button = window_control_button("−", "Свернуть");
    let maximize_button = window_control_button("+", "Развернуть на весь экран");
    let close_button = window_control_button("×", "Закрыть");
    close_button.add_css_class("nfk-window-close");

    {
        let win = window.clone();
        minimize_button.connect_clicked(move |_| win.minimize());
    }
    {
        let win = window.clone();
        maximize_button.connect_clicked(move |_| {
            if win.is_maximized() {
                win.unmaximize();
            } else {
                win.maximize();
            }
        });
    }
    {
        let win = window.clone();
        close_button.connect_clicked(move |_| win.close());
    }
    {
        let button = maximize_button.clone();
        window.connect_maximized_notify(move |win| {
            button.set_tooltip_text(Some(if win.is_maximized() {
                "Восстановить"
            } else {
                "Развернуть на весь экран"
            }));
        });
    }

    let window_controls = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    window_controls.add_css_class("nfk-window-controls");
    window_controls.set_valign(gtk::Align::Center);
    window_controls.append(&minimize_button);
    window_controls.append(&maximize_button);
    window_controls.append(&close_button);
    header.pack_end(&window_controls);

    window.set_titlebar(Some(&header));

    // --- Строка меню ----------------------------------------------------
    let menubar = gtk::PopoverMenuBar::from_model(Some(&menu::build()));
    menubar.add_css_class("nfk-menubar");
    let menu_separator = gtk::Separator::new(gtk::Orientation::Horizontal);

    // --- Панель поиска и замены ----------------------------------------
    let find_entry = PlainEntry::new("Найти", "Введите текст для поиска");

    let find_status = gtk::Label::new(None);
    find_status.add_css_class("nfk-search-status");
    find_status.set_xalign(0.0);
    find_status.set_width_chars(13);
    find_status.set_single_line_mode(true);

    let match_case_button = gtk::ToggleButton::with_label("Aa");
    match_case_button.add_css_class("flat");
    match_case_button.set_tooltip_text(Some("Учитывать регистр"));
    match_case_button.set_focus_on_click(false);

    let prev_button = gtk::Button::from_icon_name("go-up-symbolic");
    prev_button.add_css_class("flat");
    prev_button.set_tooltip_text(Some("Предыдущее совпадение (Shift+Enter)"));
    prev_button.set_focus_on_click(false);

    let next_button = gtk::Button::from_icon_name("go-down-symbolic");
    next_button.add_css_class("flat");
    next_button.set_tooltip_text(Some("Следующее совпадение (Enter)"));
    next_button.set_focus_on_click(false);

    let close_find_button = gtk::Button::from_icon_name("window-close-symbolic");
    close_find_button.add_css_class("flat");
    close_find_button.set_tooltip_text(Some("Закрыть поиск (Esc)"));
    close_find_button.set_focus_on_click(false);

    let find_row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    find_row.append(find_entry.root());
    find_row.append(&find_status);
    find_row.append(&match_case_button);
    find_row.append(&prev_button);
    find_row.append(&next_button);
    find_row.append(&close_find_button);

    let replace_entry = PlainEntry::new("Заменить на", "Текст замены");

    let replace_one_button = gtk::Button::with_label("Заменить");
    replace_one_button.set_tooltip_text(Some("Заменить текущее совпадение"));
    let replace_all_button = gtk::Button::with_label("Заменить все");
    replace_all_button.set_tooltip_text(Some("Заменить все совпадения"));

    let replace_row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    replace_row.append(replace_entry.root());
    replace_row.append(&replace_one_button);
    replace_row.append(&replace_all_button);

    let replace_revealer = gtk::Revealer::builder()
        .transition_type(gtk::RevealerTransitionType::SlideDown)
        .transition_duration(140)
        .reveal_child(false)
        .child(&replace_row)
        .build();

    let find_box = gtk::Box::new(gtk::Orientation::Vertical, 6);
    find_box.add_css_class("nfk-findbar");
    find_box.append(&find_row);
    find_box.append(&replace_revealer);

    let find_content = gtk::Box::new(gtk::Orientation::Vertical, 0);
    find_content.append(&find_box);
    let find_separator = gtk::Separator::new(gtk::Orientation::Horizontal);
    find_content.append(&find_separator);

    let find_revealer = gtk::Revealer::builder()
        .transition_type(gtk::RevealerTransitionType::SlideDown)
        .transition_duration(160)
        .reveal_child(false)
        .child(&find_content)
        .build();

    // --- Текстовое поле -------------------------------------------------
    let buffer = gtk::TextBuffer::builder().enable_undo(true).build();
    let text_view = gtk::TextView::builder()
        .buffer(&buffer)
        .wrap_mode(gtk::WrapMode::None)
        .monospace(true)
        .left_margin(16)
        .right_margin(16)
        .top_margin(12)
        .bottom_margin(12)
        .pixels_above_lines(1)
        .pixels_below_lines(1)
        .pixels_inside_wrap(2)
        .accepts_tab(true)
        .cursor_visible(true)
        .build();
    text_view.update_property(&[gtk::accessible::Property::Label("Текст документа")]);
    text_view.add_css_class("nfk-editor");
    text_view.add_css_class(&style::zoom_class(DEFAULT_ZOOM));
    text_view.set_hexpand(true);
    text_view.set_vexpand(true);

    let scrolled = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Automatic)
        .vscrollbar_policy(gtk::PolicyType::Automatic)
        .hexpand(true)
        .vexpand(true)
        .child(&text_view)
        .build();

    // Обход проблемы Wayland-сессий (наблюдается в KWin/Plasma): источник
    // PRIMARY selection для выделения в GtkTextView может быть сразу отменён
    // композитором, из-за чего GtkTextBuffer сбрасывает выделение. Отключаем
    // публикацию выделения редактора в PRIMARY selection, чтобы выделение
    // надёжно сохранялось. Обычный буфер обмена (Ctrl+C/Ctrl+V) не затрагивается.
    let editor_primary_guard = PrimarySelectionGuard::new(&buffer, &text_view);

    // --- Строка состояния -----------------------------------------------
    let status_position = gtk::Label::new(Some("Стр 1, стлб 1"));
    status_position.add_css_class("nfk-status-position");
    status_position.set_xalign(0.0);

    let status_chars = gtk::Label::new(Some("Символов: 0"));
    status_chars.add_css_class("nfk-status-muted");
    status_chars.set_xalign(0.0);

    let status_language = gtk::Label::new(None);
    status_language.add_css_class("nfk-status-muted");
    status_language.set_xalign(0.0);
    status_language.set_tooltip_text(Some("Язык подсветки синтаксиса"));
    status_language.set_visible(false);

    let status_spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    status_spacer.set_hexpand(true);

    let status_zoom = gtk::Label::new(Some("100%"));
    let status_newline = gtk::Label::new(Some(NewlineStyle::Lf.short_label()));
    let status_encoding = gtk::Label::new(Some(TextEncoding::Utf8.label()));
    for label in [&status_zoom, &status_newline, &status_encoding] {
        label.add_css_class("nfk-status-muted");
        label.set_xalign(0.0);
    }
    status_zoom.set_tooltip_text(Some("Масштаб текста (Ctrl+колесо мыши)"));
    status_newline.set_tooltip_text(Some("Переводы строк"));
    status_encoding.set_tooltip_text(Some("Кодировка файла"));

    let status_bar = gtk::Box::new(gtk::Orientation::Horizontal, 14);
    status_bar.add_css_class("nfk-status");
    status_bar.append(&status_position);
    status_bar.append(&status_chars);
    status_bar.append(&status_language);
    status_bar.append(&status_spacer);
    status_bar.append(&status_zoom);
    status_bar.append(&status_newline);
    status_bar.append(&status_encoding);

    let status_wrap = gtk::Box::new(gtk::Orientation::Vertical, 0);
    status_wrap.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
    status_wrap.append(&status_bar);

    // --- Компоновка окна ------------------------------------------------
    let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
    root.append(&menubar);
    root.append(&menu_separator);
    root.append(&find_revealer);
    root.append(&scrolled);
    root.append(&status_wrap);
    window.set_child(Some(&root));

    let state = Rc::new(WindowState {
        app: glib::WeakRef::new(),
        window: glib::WeakRef::new(),
        buffer,
        text_view,
        scrolled,
        editor_primary_guard,
        title_label,
        status_wrap,
        status_position,
        status_chars,
        status_language,
        status_zoom,
        status_newline,
        status_encoding,
        find_revealer,
        replace_revealer,
        find_entry,
        replace_entry,
        match_case_button,
        find_status,
        prev_button,
        next_button,
        close_find_button,
        replace_one_button,
        replace_all_button,
        doc: RefCell::new(DocumentMeta {
            path: None,
            encoding: TextEncoding::Utf8,
            newline: NewlineStyle::Lf,
            saved_encoding: TextEncoding::Utf8,
            saved_newline: NewlineStyle::Lf,
        }),
        syntax: SyntaxState::new(),
        zoom: Cell::new(DEFAULT_ZOOM),
        dialog_open: Cell::new(false),
        allow_close: Cell::new(false),
        find_anchor: Cell::new(None),
        suppress_find_refresh: Cell::new(false),
    });

    state.app.set(Some(app));
    state.window.set(Some(&window));

    install_actions(&state, &window);
    connect_signals(&state, &window);

    let mut startup_error: Option<(String, String)> = None;
    if let Some(file) = initial {
        match file.path() {
            Some(path) => {
                if path.exists() {
                    if let Err(error) = state.load_path(&path) {
                        startup_error = Some((
                            "Не удалось открыть файл".to_string(),
                            format!("{}\n\n{error}", path.display()),
                        ));
                    }
                } else {
                    state.start_new_at_path(path);
                }
            }
            None => {
                startup_error = Some((
                    "Не удалось открыть файл".to_string(),
                    "Поддерживаются только локальные файлы.".to_string(),
                ));
            }
        }
    }

    window.present();
    state.focus_editor();

    if let Some((message, detail)) = startup_error {
        show_error(&window, &message, &detail);
    }

    state
}

// ============================================================================
// Действия окна
// ============================================================================

fn install_actions(state: &Rc<WindowState>, window: &gtk::ApplicationWindow) {
    add_simple_action(state, window, "new-window", |st| {
        if let Some(app) = st.app.upgrade() {
            create(&app, None);
        }
    });

    add_simple_action(state, window, "open", |st| {
        guard_unsaved(st, open_file_dialog);
    });

    add_simple_action(state, window, "save", |st| {
        save_document(st.clone(), Box::new(|_, _| {}));
    });

    add_simple_action(state, window, "save-as", |st| {
        save_as_dialog(st.clone(), Box::new(|_, _| {}));
    });

    add_simple_action(state, window, "close", |st| {
        if let Some(win) = st.window.upgrade() {
            win.close();
        }
    });

    add_simple_action(state, window, "undo", |st| {
        if !st.find_bar_has_focus() && st.buffer.can_undo() {
            st.buffer.undo();
            st.scroll_cursor_visible();
        }
    });
    add_simple_action(state, window, "redo", |st| {
        if !st.find_bar_has_focus() && st.buffer.can_redo() {
            st.buffer.redo();
            st.scroll_cursor_visible();
        }
    });
    add_simple_action(state, window, "cut", |st| {
        if !st.find_bar_has_focus() {
            st.text_view.emit_cut_clipboard();
        }
    });
    add_simple_action(state, window, "copy", |st| {
        if !st.find_bar_has_focus() {
            st.text_view.emit_copy_clipboard();
        }
    });
    add_simple_action(state, window, "paste", |st| {
        if !st.find_bar_has_focus() {
            st.text_view.emit_paste_clipboard();
        }
    });
    add_simple_action(state, window, "delete", |st| {
        if !st.find_bar_has_focus() {
            st.delete_selection_or_char();
        }
    });
    add_simple_action(state, window, "select-all", |st| {
        if !st.find_bar_has_focus() {
            st.select_all();
        }
    });
    add_simple_action(state, window, "insert-date", |st| {
        st.insert_datetime();
    });

    add_simple_action(state, window, "find", |st| st.open_find(false));
    add_simple_action(state, window, "replace", |st| st.open_find(true));
    add_simple_action(state, window, "find-next", |st| st.find_next(true));

    add_simple_action(state, window, "zoom-in", |st| {
        st.set_zoom(st.zoom.get() + ZOOM_STEP);
    });
    add_simple_action(state, window, "zoom-out", |st| {
        st.set_zoom(st.zoom.get() - ZOOM_STEP);
    });
    add_simple_action(state, window, "zoom-reset", |st| {
        st.set_zoom(DEFAULT_ZOOM);
    });

    add_simple_action(state, window, "about", |st| st.show_about());

    // --- Кодировка (радио-пункты) --------------------------------------
    let encoding_action = gio::SimpleAction::new_stateful(
        "encoding",
        Some(&String::static_variant_type()),
        &TextEncoding::Utf8.id().to_variant(),
    );
    let encoding_hint = glib::Variant::array_from_iter::<String>(
        TextEncoding::ALL
            .iter()
            .map(|encoding| encoding.id().to_variant()),
    );
    encoding_action.set_state_hint(Some(&encoding_hint));
    {
        let weak = Rc::downgrade(state);
        encoding_action.connect_change_state(move |action, value| {
            let Some(st) = weak.upgrade() else {
                return;
            };
            let Some(encoding) = value
                .and_then(|variant| variant.str())
                .and_then(TextEncoding::from_id)
            else {
                return;
            };
            action.set_state(&encoding.id().to_variant());
            let changed = {
                let mut doc = st.doc.borrow_mut();
                if doc.encoding == encoding {
                    false
                } else {
                    doc.encoding = encoding;
                    true
                }
            };
            if changed {
                st.update_status();
                st.update_title();
            }
        });
    }
    window.add_action(&encoding_action);

    // --- Концы строк (радио-пункты) ------------------------------------
    let newline_action = gio::SimpleAction::new_stateful(
        "line-ending",
        Some(&String::static_variant_type()),
        &NewlineStyle::Lf.id().to_variant(),
    );
    let newline_hint = glib::Variant::array_from_iter::<String>(
        NewlineStyle::ALL
            .iter()
            .map(|style| style.id().to_variant()),
    );
    newline_action.set_state_hint(Some(&newline_hint));
    {
        let weak = Rc::downgrade(state);
        newline_action.connect_change_state(move |action, value| {
            let Some(st) = weak.upgrade() else {
                return;
            };
            let Some(style) = value
                .and_then(|variant| variant.str())
                .and_then(NewlineStyle::from_id)
            else {
                return;
            };
            action.set_state(&style.id().to_variant());
            let changed = {
                let mut doc = st.doc.borrow_mut();
                if doc.newline == style {
                    false
                } else {
                    doc.newline = style;
                    true
                }
            };
            if changed {
                st.update_status();
                st.update_title();
            }
        });
    }
    window.add_action(&newline_action);

    // --- Перенос по словам ---------------------------------------------
    let wrap_action = gio::SimpleAction::new_stateful("word-wrap", None, &false.to_variant());
    {
        let weak = Rc::downgrade(state);
        wrap_action.connect_change_state(move |action, value| {
            let Some(st) = weak.upgrade() else {
                return;
            };
            let enabled = value
                .and_then(|variant| variant.get::<bool>())
                .unwrap_or(false);
            action.set_state(&enabled.to_variant());
            st.text_view.set_wrap_mode(if enabled {
                gtk::WrapMode::WordChar
            } else {
                gtk::WrapMode::None
            });
        });
    }
    window.add_action(&wrap_action);

    // --- Подсветка синтаксиса ------------------------------------------
    let syntax_action =
        gio::SimpleAction::new_stateful("syntax-highlighting", None, &true.to_variant());
    {
        let weak = Rc::downgrade(state);
        syntax_action.connect_change_state(move |action, value| {
            let Some(st) = weak.upgrade() else {
                return;
            };
            let enabled = value
                .and_then(|variant| variant.get::<bool>())
                .unwrap_or(true);
            action.set_state(&enabled.to_variant());
            if st.syntax.enabled.replace(enabled) == enabled {
                return;
            }
            if enabled {
                st.schedule_highlight();
            } else {
                syntax::clear(&st.buffer);
            }
            st.update_language_status();
        });
    }
    window.add_action(&syntax_action);

    // --- Строка состояния ----------------------------------------------
    let status_action = gio::SimpleAction::new_stateful("show-status", None, &true.to_variant());
    {
        let weak = Rc::downgrade(state);
        status_action.connect_change_state(move |action, value| {
            let Some(st) = weak.upgrade() else {
                return;
            };
            let visible = value
                .and_then(|variant| variant.get::<bool>())
                .unwrap_or(true);
            action.set_state(&visible.to_variant());
            st.status_wrap.set_visible(visible);
        });
    }
    window.add_action(&status_action);

    // --- Полноэкранный режим -------------------------------------------
    let fullscreen_action =
        gio::SimpleAction::new_stateful("fullscreen", None, &false.to_variant());
    {
        let weak = Rc::downgrade(state);
        fullscreen_action.connect_change_state(move |action, value| {
            let Some(st) = weak.upgrade() else {
                return;
            };
            let active = value
                .and_then(|variant| variant.get::<bool>())
                .unwrap_or(false);
            action.set_state(&active.to_variant());
            if let Some(win) = st.window.upgrade() {
                if active {
                    win.fullscreen();
                } else {
                    win.unfullscreen();
                }
            }
        });
    }
    window.add_action(&fullscreen_action);
}

fn add_simple_action<F>(
    state: &Rc<WindowState>,
    window: &gtk::ApplicationWindow,
    name: &str,
    callback: F,
) where
    F: Fn(&Rc<WindowState>) + 'static,
{
    let action = gio::SimpleAction::new(name, None);
    let weak = Rc::downgrade(state);
    action.connect_activate(move |_, _| {
        if let Some(st) = weak.upgrade() {
            callback(&st);
        }
    });
    window.add_action(&action);
}

// ============================================================================
// Сигналы интерфейса
// ============================================================================

fn connect_signals(state: &Rc<WindowState>, window: &gtk::ApplicationWindow) {
    // Изменение текста: пересчитываем счётчик символов и результаты поиска.
    {
        let weak = Rc::downgrade(state);
        state.buffer.connect_changed(move |_| {
            if let Some(st) = weak.upgrade() {
                st.find_anchor.set(None);
                st.update_status();
                st.refresh_find_after_change();
                st.schedule_highlight();
            }
        });
    }

    // Перемещение курсора/выделения.
    {
        let weak = Rc::downgrade(state);
        state.buffer.connect_mark_set(move |_, _, _| {
            if let Some(st) = weak.upgrade() {
                st.update_status();
            }
        });
    }

    // Появление/снятие звёздочки несохранённых изменений.
    {
        let weak = Rc::downgrade(state);
        state.buffer.connect_modified_changed(move |_| {
            if let Some(st) = weak.upgrade() {
                st.update_title();
            }
        });
    }

    // Панель поиска.
    {
        let weak = Rc::downgrade(state);
        state.find_entry.connect_changed(move |_| {
            if let Some(st) = weak.upgrade() {
                st.find_anchor.set(None);
                st.refresh_find_status(None);
            }
        });
    }
    {
        let weak = Rc::downgrade(state);
        state.match_case_button.connect_toggled(move |_| {
            if let Some(st) = weak.upgrade() {
                st.find_anchor.set(None);
                st.refresh_find_status(None);
            }
        });
    }
    // Смена фокуса в окне: если фокус ушёл в поле поиска/замены или вернулся
    // в редактор, соответствующим образом включаем действия редактирования.
    // Важно следить за focus-widget окна: фокус находится на внутреннем
    // TextView поля PlainEntry, а не на корневом контейнере поля.
    {
        let weak = Rc::downgrade(state);
        window.connect_focus_widget_notify(move |_| {
            if let Some(st) = weak.upgrade() {
                st.update_edit_actions_enabled();
            }
        });
    }
    {
        let weak = Rc::downgrade(state);
        state.prev_button.connect_clicked(move |_| {
            if let Some(st) = weak.upgrade() {
                st.find_next(false);
                st.find_entry.grab_focus();
            }
        });
    }
    {
        let weak = Rc::downgrade(state);
        state.next_button.connect_clicked(move |_| {
            if let Some(st) = weak.upgrade() {
                st.find_next(true);
                st.find_entry.grab_focus();
            }
        });
    }
    {
        let weak = Rc::downgrade(state);
        state.close_find_button.connect_clicked(move |_| {
            if let Some(st) = weak.upgrade() {
                st.close_find();
            }
        });
    }
    {
        let weak = Rc::downgrade(state);
        state.replace_one_button.connect_clicked(move |_| {
            if let Some(st) = weak.upgrade() {
                st.replace_current();
                st.replace_entry.grab_focus();
            }
        });
    }
    {
        let weak = Rc::downgrade(state);
        state.replace_all_button.connect_clicked(move |_| {
            if let Some(st) = weak.upgrade() {
                st.replace_all();
                st.replace_entry.grab_focus();
            }
        });
    }

    {
        let weak = Rc::downgrade(state);
        state.find_entry.connect_activate(move |shift| {
            if let Some(st) = weak.upgrade() {
                st.find_next(!shift);
            }
        });
    }
    {
        let weak = Rc::downgrade(state);
        state.find_entry.connect_escape(move || {
            if let Some(st) = weak.upgrade() {
                st.close_find();
            }
        });
    }
    {
        let weak = Rc::downgrade(state);
        state.find_entry.connect_find_next(move |shift| {
            if let Some(st) = weak.upgrade() {
                st.find_next(!shift);
            }
        });
    }
    {
        let weak = Rc::downgrade(state);
        state.replace_entry.connect_activate(move |_| {
            if let Some(st) = weak.upgrade() {
                st.replace_current();
            }
        });
    }
    {
        let weak = Rc::downgrade(state);
        state.replace_entry.connect_escape(move || {
            if let Some(st) = weak.upgrade() {
                st.close_find();
            }
        });
    }
    {
        let weak = Rc::downgrade(state);
        state.replace_entry.connect_find_next(move |shift| {
            if let Some(st) = weak.upgrade() {
                st.find_next(!shift);
            }
        });
    }

    // Прокрутка текста колесом мыши и тачпадом, Ctrl + колесо — масштабирование.
    // Обрабатываем прокрутку явно через adjustment, чтобы колесо и тачпад
    // работали одинаково в X11 и Wayland независимо от цепочки событий GTK.
    {
        let scroll = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::BOTH_AXES);
        scroll.set_propagation_phase(gtk::PropagationPhase::Capture);
        let weak = Rc::downgrade(state);
        let accumulator = Rc::new(Cell::new(0.0_f64));
        scroll.connect_scroll(move |controller, dx, dy| {
            let Some(st) = weak.upgrade() else {
                return glib::Propagation::Proceed;
            };
            let modifiers = controller.current_event_state();
            if modifiers.contains(gdk::ModifierType::CONTROL_MASK) {
                if dy == 0.0 {
                    return glib::Propagation::Stop;
                }
                let total = accumulator.get() + dy;
                if total <= -0.5 {
                    accumulator.set(0.0);
                    st.set_zoom(st.zoom.get() + ZOOM_STEP);
                } else if total >= 0.5 {
                    accumulator.set(0.0);
                    st.set_zoom(st.zoom.get() - ZOOM_STEP);
                } else {
                    accumulator.set(total);
                }
                return glib::Propagation::Stop;
            }

            accumulator.set(0.0);
            let (dx, dy) = if modifiers.contains(gdk::ModifierType::SHIFT_MASK) {
                (dy, dx)
            } else {
                (dx, dy)
            };
            let unit = controller.unit();
            let scroll_axis = |adjustment: &gtk::Adjustment, delta: f64| {
                if delta == 0.0 {
                    return;
                }
                let value = scroll_target_value(
                    adjustment.value(),
                    adjustment.lower(),
                    adjustment.upper(),
                    adjustment.page_size(),
                    delta,
                    unit,
                );
                adjustment.set_value(value);
            };
            scroll_axis(&st.scrolled.hadjustment(), dx);
            scroll_axis(&st.scrolled.vadjustment(), dy);
            glib::Propagation::Stop
        });
        state.text_view.add_controller(scroll);
    }

    // Синхронизация галочки «Полноэкранный режим», если режим сменил оконный менеджер.
    {
        let weak = Rc::downgrade(state);
        window.connect_fullscreened_notify(move |win| {
            if let Some(st) = weak.upgrade() {
                st.set_action_state("fullscreen", &win.is_fullscreen().to_variant());
            }
        });
    }

    // Закрытие окна с проверкой несохранённых изменений.
    // Этот обработчик намеренно хранит сильную ссылку на состояние: пока окно
    // существует, оно является владельцем WindowState.
    {
        let st = state.clone();
        window.connect_close_request(move |_| {
            if st.allow_close.get() || !st.is_dirty() {
                st.reattach_primary_selections();
                return glib::Propagation::Proceed;
            }
            let st_for_guard = st.clone();
            guard_unsaved(&st_for_guard, move |st| {
                st.reattach_primary_selections();
                st.allow_close.set(true);
                if let Some(win) = st.window.upgrade() {
                    win.close();
                }
            });
            glib::Propagation::Stop
        });
    }
}

// ============================================================================
// Логика WindowState
// ============================================================================

impl WindowState {
    fn display_name(&self) -> String {
        let doc = self.doc.borrow();
        doc.path
            .as_ref()
            .and_then(|path| path.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| UNTITLED_NAME.to_string())
    }

    fn is_dirty(&self) -> bool {
        let doc = self.doc.borrow();
        self.buffer.is_modified()
            || doc.encoding != doc.saved_encoding
            || doc.newline != doc.saved_newline
    }

    fn update_title(&self) {
        let name = self.display_name();
        let path_text = self
            .doc
            .borrow()
            .path
            .as_ref()
            .map(|path| path.display().to_string());
        let dirty = self.is_dirty();
        let title = if dirty {
            format!("● {name} — {APP_NAME}")
        } else {
            format!("{name} — {APP_NAME}")
        };

        if let Some(window) = self.window.upgrade() {
            window.set_title(Some(&title));
        }
        self.title_label.set_label(&title);
        self.title_label
            .set_tooltip_text(Some(path_text.as_deref().unwrap_or("Новый документ")));
    }

    fn update_status(&self) {
        let insert = self.buffer.get_insert();
        let iter = self.buffer.iter_at_mark(&insert);
        self.status_position.set_label(&format!(
            "Стр {}, стлб {}",
            iter.line() + 1,
            iter.line_offset() + 1
        ));
        self.status_chars
            .set_label(&format!("Символов: {}", self.buffer.char_count()));
        self.status_zoom.set_label(&format!("{}%", self.zoom.get()));

        let doc = self.doc.borrow();
        self.status_newline.set_label(doc.newline.short_label());
        self.status_newline
            .set_tooltip_text(Some(doc.newline.label()));
        self.status_encoding.set_label(doc.encoding.label());
    }

    fn set_action_state(&self, name: &str, value: &glib::Variant) {
        if let Some(window) = self.window.upgrade() {
            if let Some(action) = window
                .lookup_action(name)
                .and_then(|action| action.downcast::<gio::SimpleAction>().ok())
            {
                action.set_state(value);
            }
        }
    }

    fn set_simple_action_enabled(&self, name: &str, enabled: bool) {
        if let Some(window) = self.window.upgrade() {
            if let Some(action) = window
                .lookup_action(name)
                .and_then(|action| action.downcast::<gio::SimpleAction>().ok())
            {
                action.set_enabled(enabled);
            }
        }
    }

    fn sync_document_actions(&self) {
        let (encoding, newline) = {
            let doc = self.doc.borrow();
            (doc.encoding, doc.newline)
        };
        self.set_action_state("encoding", &encoding.id().to_variant());
        self.set_action_state("line-ending", &newline.id().to_variant());
    }

    fn update_language_status(&self) {
        if self.syntax.enabled.get() {
            if let Some(language) = self.syntax.language.get() {
                self.status_language.set_label(language.label());
                self.status_language
                    .set_tooltip_text(Some(&format!("Язык подсветки: {}", language.label())));
                self.status_language.set_visible(true);
                return;
            }
        }
        self.status_language.set_visible(false);
    }

    fn schedule_highlight(self: &Rc<Self>) {
        if !self.syntax.enabled.get() || self.syntax.language.get().is_none() {
            return;
        }
        if self.syntax.scheduled.replace(true) {
            return;
        }
        let weak = Rc::downgrade(self);
        glib::timeout_add_local_once(std::time::Duration::from_millis(120), move || {
            let Some(state) = weak.upgrade() else {
                return;
            };
            state.syntax.scheduled.set(false);
            state.apply_highlight();
        });
    }

    fn apply_highlight(&self) {
        let Some(language) = self.syntax.language.get() else {
            syntax::clear(&self.buffer);
            return;
        };
        if !self.syntax.enabled.get() {
            syntax::clear(&self.buffer);
            return;
        }
        let dark = syntax::is_dark_theme(&self.text_view);
        syntax::highlight(&self.buffer, language, dark);
    }

    fn set_language_for_path(self: &Rc<Self>, path: &Path) {
        let language = Language::from_path(path);
        self.syntax.language.set(language);
        self.update_language_status();
        if language.is_some() && self.syntax.enabled.get() {
            self.schedule_highlight();
        } else {
            syntax::clear(&self.buffer);
        }
    }

    fn set_zoom(&self, zoom: i32) {
        let zoom = zoom.clamp(MIN_ZOOM, MAX_ZOOM);
        let previous = self.zoom.replace(zoom);
        if previous == zoom {
            return;
        }
        self.text_view
            .remove_css_class(&style::zoom_class(previous));
        self.text_view.add_css_class(&style::zoom_class(zoom));
        self.status_zoom.set_label(&format!("{zoom}%"));
        self.set_simple_action_enabled("zoom-in", zoom < MAX_ZOOM);
        self.set_simple_action_enabled("zoom-out", zoom > MIN_ZOOM);
    }

    fn scroll_cursor_visible(&self) {
        self.text_view
            .scroll_to_mark(&self.buffer.get_insert(), 0.15, false, 0.0, 0.0);
    }

    fn focus_editor(&self) {
        self.text_view.grab_focus();
    }

    fn find_bar_has_focus(&self) -> bool {
        let Some(window) = self.window.upgrade() else {
            return false;
        };
        let Some(focus) = gtk::prelude::GtkWindowExt::focus(&window) else {
            return false;
        };
        focus.is_ancestor(self.find_entry.root()) || focus.is_ancestor(self.replace_entry.root())
    }

    fn update_edit_actions_enabled(&self) {
        let enabled = !self.find_bar_has_focus();
        for action in [
            "undo",
            "redo",
            "cut",
            "copy",
            "paste",
            "delete",
            "select-all",
        ] {
            self.set_simple_action_enabled(action, enabled);
        }
    }

    fn reattach_primary_selections(&self) {
        self.editor_primary_guard.reattach();
        self.find_entry.reattach_primary_selection();
        self.replace_entry.reattach_primary_selection();
    }

    fn hide_find(&self) {
        self.find_revealer.set_reveal_child(false);
        self.replace_revealer.set_reveal_child(false);
        self.find_anchor.set(None);
    }

    fn close_find(&self) {
        let anchor = self.find_anchor.get();
        self.hide_find();
        self.focus_editor();
        // Оставляем найденное совпадение выделенным в редакторе, чтобы его
        // можно было сразу заменить вводом текста, скопировать или вырезать.
        if let Some((start_offset, end_offset)) = anchor {
            let start = self.buffer.iter_at_offset(start_offset);
            let end = self.buffer.iter_at_offset(end_offset);
            self.buffer.select_range(&start, &end);
            self.scroll_cursor_visible();
        }
    }

    fn open_find(&self, replace: bool) {
        // При первом открытии панели подставляем выделенное в редакторе слово.
        // Если панель уже открыта, сохраняем уже введённый запрос.
        if !self.find_revealer.reveals_child() {
            self.find_anchor.set(None);
            if let Some((start, end)) = self.buffer.selection_bounds() {
                let selected = self.buffer.text(&start, &end, true);
                if !selected.is_empty()
                    && !selected.contains('\n')
                    && selected.chars().count() <= 200
                {
                    self.find_entry.set_text(&selected);
                    // Если выделение уже является совпадением, запоминаем его,
                    // чтобы Enter/F3 искал следующее вхождение, а не то же самое.
                    let bounds = (start.offset(), end.offset());
                    let matches = find_matches(
                        &self.buffer,
                        selected.as_str(),
                        self.match_case_button.is_active(),
                    );
                    if matches.contains(&bounds) {
                        self.find_anchor.set(Some(bounds));
                    }
                }
            }
        } else if self.find_entry.text().is_empty() {
            self.find_anchor.set(None);
        }

        self.replace_revealer.set_reveal_child(replace);
        if replace {
            self.replace_one_button.set_sensitive(true);
            self.replace_all_button.set_sensitive(true);
        }
        self.find_revealer.set_reveal_child(true);
        self.refresh_find_status(None);

        // Даём revealer-анимации и раскладке создать виджет, затем фокусируем поле.
        let entry = self.find_entry.clone();
        glib::idle_add_local_once(move || {
            entry.grab_focus();
            entry.select_all();
        });
    }

    fn refresh_find_after_change(&self) {
        if self.suppress_find_refresh.get() {
            return;
        }
        if self.find_revealer.reveals_child() {
            self.refresh_find_status(None);
        }
    }

    fn refresh_find_status(&self, current: Option<usize>) {
        let query = self.find_entry.text();
        if query.is_empty() {
            self.find_status.set_label("");
            return;
        }
        let matches = find_matches(
            &self.buffer,
            query.as_str(),
            self.match_case_button.is_active(),
        );
        if matches.is_empty() {
            self.find_status.set_label("Не найдено");
        } else if let Some(index) = current {
            self.find_status
                .set_label(&format!("{} из {}", index + 1, matches.len()));
        } else {
            self.find_status
                .set_label(&format!("Найдено: {}", matches.len()));
        }
    }

    /// Текущие границы совпадения, от которого нужно искать следующее.
    /// Пока фокус в панели поиска, выделение буфера недоступно, поэтому
    /// используем сохранённую «закладку» find_anchor.
    fn current_find_bounds(&self) -> Option<(i32, i32)> {
        if self.find_bar_has_focus() {
            self.find_anchor.get()
        } else {
            self.buffer
                .selection_bounds()
                .map(|(start, end)| (start.offset(), end.offset()))
        }
    }

    /// Выделяет совпадение с индексом `index` и обновляет статус/закладку.
    fn select_match(&self, index: usize, matches: &[(i32, i32)]) -> Option<(i32, i32)> {
        let (start_offset, end_offset) = *matches.get(index)?;
        let start = self.buffer.iter_at_offset(start_offset);
        let end = self.buffer.iter_at_offset(end_offset);
        self.buffer.select_range(&start, &end);
        self.scroll_cursor_visible();
        self.find_anchor.set(Some((start_offset, end_offset)));
        self.find_status
            .set_label(&format!("{} из {}", index + 1, matches.len()));
        Some((start_offset, end_offset))
    }

    /// Ищет следующее/предыдущее совпадение, выделяет его и возвращает
    /// границы выделенного совпадения.
    fn find_next_internal(&self, forward: bool) -> Option<(i32, i32)> {
        let query = self.find_entry.text().to_string();
        if query.is_empty() {
            self.open_find(self.replace_revealer.reveals_child());
            return None;
        }

        let matches = find_matches(&self.buffer, &query, self.match_case_button.is_active());
        if matches.is_empty() {
            self.find_status.set_label("Не найдено");
            return None;
        }

        let count = matches.len();
        let selection = self
            .buffer
            .selection_bounds()
            .map(|(start, end)| (start.offset(), end.offset()));
        let cursor = self.buffer.iter_at_mark(&self.buffer.get_insert()).offset();
        let current_bounds = self.current_find_bounds();

        let index = if let Some(current) =
            current_bounds.and_then(|bounds| matches.iter().position(|matched| *matched == bounds))
        {
            if forward {
                (current + 1) % count
            } else {
                (current + count - 1) % count
            }
        } else if forward {
            let probe = selection.map(|(_, end)| end).unwrap_or(cursor);
            matches
                .iter()
                .position(|(start, _)| *start >= probe)
                .unwrap_or(0)
        } else {
            let probe = selection.map(|(start, _)| start).unwrap_or(cursor);
            matches
                .iter()
                .rposition(|(_, end)| *end <= probe)
                .unwrap_or(count - 1)
        };

        self.select_match(index, &matches)
    }

    fn find_next(&self, forward: bool) {
        self.find_next_internal(forward);
    }

    fn replace_current(&self) {
        let query = self.find_entry.text().to_string();
        if query.is_empty() {
            return;
        }
        let match_case = self.match_case_button.is_active();

        let selection_matches = self
            .current_find_bounds()
            .map(|(start_offset, end_offset)| {
                let start = self.buffer.iter_at_offset(start_offset);
                let end = self.buffer.iter_at_offset(end_offset);
                let selected = self.buffer.text(&start, &end, true).to_string();
                if match_case {
                    selected == query
                } else {
                    selected.to_lowercase() == query.to_lowercase()
                }
            })
            .unwrap_or(false);

        let bounds = if selection_matches {
            self.current_find_bounds()
        } else {
            // Текущее выделение не совпадает с запросом — сначала находим
            // очередное совпадение и сразу заменяем его.
            self.find_next_internal(true)
        };
        let Some((start_offset, end_offset)) = bounds else {
            return;
        };

        let replacement = self.replace_entry.text().to_string();
        let start = self.buffer.iter_at_offset(start_offset);
        let end = self.buffer.iter_at_offset(end_offset);
        self.buffer.select_range(&start, &end);

        self.buffer.begin_user_action();
        self.buffer.delete_selection(true, true);
        self.buffer.insert_at_cursor(&replacement);
        self.buffer.end_user_action();

        self.find_anchor.set(None);
        // После замены ищем следующее совпадение от курсора.
        self.find_next(true);
    }

    fn replace_all(&self) {
        let query = self.find_entry.text().to_string();
        if query.is_empty() {
            return;
        }
        let matches = find_matches(&self.buffer, &query, self.match_case_button.is_active());
        if matches.is_empty() {
            self.find_status.set_label("Не найдено");
            return;
        }

        let replacement = self.replace_entry.text().to_string();
        let count = matches.len();

        self.suppress_find_refresh.set(true);
        self.buffer.begin_user_action();
        // Заменяем с конца, чтобы смещения ещё не обработанных совпадений не менялись.
        for (start_offset, end_offset) in matches.into_iter().rev() {
            let mut start = self.buffer.iter_at_offset(start_offset);
            let mut end = self.buffer.iter_at_offset(end_offset);
            self.buffer.delete(&mut start, &mut end);
            let mut insert_at = self.buffer.iter_at_offset(start_offset);
            self.buffer.insert(&mut insert_at, &replacement);
        }
        self.buffer.end_user_action();
        self.suppress_find_refresh.set(false);

        self.find_anchor.set(None);
        self.find_status.set_label(&format!("Заменено: {count}"));
    }

    fn insert_datetime(&self) {
        let timestamp = glib::DateTime::now_local()
            .ok()
            .and_then(|datetime| datetime.format("%H:%M %d.%m.%Y").ok())
            .map(|value| value.to_string())
            .unwrap_or_default();
        if timestamp.is_empty() {
            return;
        }

        self.buffer.begin_user_action();
        if self.buffer.selection_bounds().is_some() {
            self.buffer.delete_selection(true, true);
        }
        self.buffer.insert_at_cursor(&timestamp);
        self.buffer.end_user_action();
        self.focus_editor();
    }

    fn delete_selection_or_char(&self) {
        self.buffer.begin_user_action();
        if self.buffer.selection_bounds().is_some() {
            self.buffer.delete_selection(true, true);
        } else {
            let mut start = self.buffer.iter_at_mark(&self.buffer.get_insert());
            let mut end = start;
            if end.forward_char() {
                self.buffer.delete_interactive(&mut start, &mut end, true);
            }
        }
        self.buffer.end_user_action();
    }

    fn select_all(&self) {
        let start = self.buffer.start_iter();
        let end = self.buffer.end_iter();
        self.buffer.select_range(&start, &end);
        self.focus_editor();
    }

    fn start_new_at_path(self: &Rc<Self>, path: PathBuf) {
        self.buffer.begin_irreversible_action();
        self.buffer.set_text("");
        let start = self.buffer.start_iter();
        self.buffer.place_cursor(&start);
        self.buffer.end_irreversible_action();
        self.buffer.set_modified(false);

        {
            let mut doc = self.doc.borrow_mut();
            doc.path = Some(path.clone());
            doc.encoding = TextEncoding::Utf8;
            doc.newline = NewlineStyle::Lf;
            doc.saved_encoding = TextEncoding::Utf8;
            doc.saved_newline = NewlineStyle::Lf;
        }

        self.hide_find();
        self.sync_document_actions();
        self.set_language_for_path(&path);
        self.update_title();
        self.update_status();
    }

    fn load_path(self: &Rc<Self>, path: &Path) -> Result<(), LoadError> {
        let loaded = document::load_file(path)?;

        self.buffer.begin_irreversible_action();
        self.buffer.set_text(&loaded.text);
        let start = self.buffer.start_iter();
        self.buffer.place_cursor(&start);
        self.buffer.end_irreversible_action();
        self.buffer.set_modified(false);

        {
            let mut doc = self.doc.borrow_mut();
            doc.path = Some(path.to_path_buf());
            doc.encoding = loaded.encoding;
            doc.newline = loaded.newline;
            doc.saved_encoding = loaded.encoding;
            doc.saved_newline = loaded.newline;
        }

        self.hide_find();
        self.sync_document_actions();
        self.set_language_for_path(path);
        self.update_title();
        self.update_status();
        self.scroll_cursor_visible();
        Ok(())
    }

    fn save_to_path(self: &Rc<Self>, path: &Path) -> Result<(), String> {
        let (text, encoding, newline) = {
            let start = self.buffer.start_iter();
            let end = self.buffer.end_iter();
            let text = self.buffer.text(&start, &end, true).to_string();
            let doc = self.doc.borrow();
            (text, doc.encoding, doc.newline)
        };

        document::save_file(path, &text, encoding, newline).map_err(|error| error.to_string())?;

        {
            let mut doc = self.doc.borrow_mut();
            doc.path = Some(path.to_path_buf());
            doc.saved_encoding = encoding;
            doc.saved_newline = newline;
        }
        self.buffer.set_modified(false);
        self.set_language_for_path(path);
        self.update_title();
        self.update_status();
        Ok(())
    }

    fn show_about(&self) {
        let Some(window) = self.window.upgrade() else {
            return;
        };
        let about = gtk::AboutDialog::builder()
            .program_name(APP_NAME)
            .version(APP_VERSION)
            .comments(
                "Простой блокнот для Linux в духе Windows Notepad.\n\
                 Написан на Rust с использованием GTK 4.",
            )
            .logo_icon_name(APP_ICON)
            .license_type(gtk::License::MitX11)
            .authors(["Kliar"])
            .copyright("© 2026 Kliar")
            .modal(true)
            .transient_for(&window)
            .build();
        about.present();
    }
}

// ============================================================================
// Поиск
// ============================================================================

fn find_matches(buffer: &gtk::TextBuffer, query: &str, match_case: bool) -> Vec<(i32, i32)> {
    if query.is_empty() {
        return Vec::new();
    }
    let flags = if match_case {
        gtk::TextSearchFlags::empty()
    } else {
        gtk::TextSearchFlags::CASE_INSENSITIVE
    };

    let mut matches = Vec::new();
    let buffer_end = buffer.end_iter().offset();
    let mut iter = buffer.start_iter();
    while let Some((start, end)) = iter.forward_search(query, flags, None) {
        let (match_start, match_end) = (start.offset(), end.offset());
        if match_end <= match_start {
            break;
        }
        matches.push((match_start, match_end));
        if match_end >= buffer_end {
            break;
        }
        iter = buffer.iter_at_offset(match_end);
    }
    matches
}

// ============================================================================
// Файловые диалоги и сохранение
// ============================================================================

fn file_filters() -> (gio::ListStore, gtk::FileFilter) {
    let text_filter = gtk::FileFilter::new();
    text_filter.set_name(Some("Текстовые файлы"));
    for pattern in TEXT_PATTERNS {
        text_filter.add_pattern(pattern);
    }

    let all_filter = gtk::FileFilter::new();
    all_filter.set_name(Some("Все файлы"));
    all_filter.add_pattern("*");

    let filters = gio::ListStore::new::<gtk::FileFilter>();
    filters.append(&text_filter);
    filters.append(&all_filter);
    (filters, text_filter)
}

fn dialog_cancelled(error: &glib::Error) -> bool {
    error.matches(gtk::DialogError::Dismissed) || error.matches(gtk::DialogError::Cancelled)
}

fn initial_folder(state: &WindowState) -> PathBuf {
    state
        .doc
        .borrow()
        .path
        .as_ref()
        .and_then(|path| path.parent().map(Path::to_path_buf))
        .filter(|folder| folder.is_dir())
        .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Спрашивает, что делать с несохранёнными изменениями, и вызывает `cont`,
/// если можно продолжать (файл сохранён или пользователь отказался от изменений).
fn guard_unsaved<F>(state: &Rc<WindowState>, cont: F)
where
    F: FnOnce(Rc<WindowState>) + 'static,
{
    if !state.is_dirty() {
        cont(state.clone());
        return;
    }
    if state.dialog_open.replace(true) {
        return;
    }
    let Some(window) = state.window.upgrade() else {
        state.dialog_open.set(false);
        return;
    };

    let name = state.display_name();
    let dialog = gtk::AlertDialog::builder()
        .modal(true)
        .message("Сохранить изменения?")
        .detail(format!(
            "Документ «{name}» содержит несохранённые изменения.\n\
             Если не сохранить их, изменения будут потеряны."
        ))
        .buttons(["Сохранить", "Не сохранять", "Отмена"])
        .default_button(0)
        .cancel_button(2)
        .build();

    let st = state.clone();
    dialog.choose(
        Some(&window),
        None::<&gio::Cancellable>,
        move |result| match result {
            Ok(0) => {
                save_document(
                    st.clone(),
                    Box::new(move |st, saved| {
                        st.dialog_open.set(false);
                        if saved {
                            cont(st.clone());
                        }
                    }),
                );
            }
            Ok(1) => {
                st.dialog_open.set(false);
                cont(st.clone());
            }
            _ => {
                st.dialog_open.set(false);
            }
        },
    );
}

fn open_file_dialog(state: Rc<WindowState>) {
    if state.dialog_open.replace(true) {
        return;
    }
    let Some(window) = state.window.upgrade() else {
        state.dialog_open.set(false);
        return;
    };

    let dialog = gtk::FileDialog::builder()
        .title("Открыть файл")
        .modal(true)
        .build();
    let (filters, text_filter) = file_filters();
    dialog.set_filters(Some(&filters));
    dialog.set_default_filter(Some(&text_filter));
    dialog.set_initial_folder(Some(&gio::File::for_path(initial_folder(&state))));

    let st = state.clone();
    dialog.open(Some(&window), None::<&gio::Cancellable>, move |result| {
        st.dialog_open.set(false);
        match result {
            Ok(file) => match file.path() {
                Some(path) => {
                    if path.exists() {
                        if let Err(error) = st.load_path(&path) {
                            if let Some(window) = st.window.upgrade() {
                                show_error(
                                    &window,
                                    "Не удалось открыть файл",
                                    &format!("{}\n\n{error}", path.display()),
                                );
                            }
                        } else {
                            st.focus_editor();
                        }
                    } else if let Some(window) = st.window.upgrade() {
                        show_error(
                            &window,
                            "Не удалось открыть файл",
                            &format!("Файл не существует:\n{}", path.display()),
                        );
                    }
                }
                None => {
                    if let Some(window) = st.window.upgrade() {
                        show_error(
                            &window,
                            "Не удалось открыть файл",
                            "Поддерживаются только локальные файлы.",
                        );
                    }
                }
            },
            Err(error) => {
                if !dialog_cancelled(&error) {
                    if let Some(window) = st.window.upgrade() {
                        show_error(&window, "Не удалось открыть файл", &error.to_string());
                    }
                }
            }
        }
    });
}

/// Сохраняет документ: в существующий файл или через диалог «Сохранить как».
fn save_document(state: Rc<WindowState>, done: SavedCallback) {
    let existing_path = state.doc.borrow().path.clone();
    if let Some(path) = existing_path {
        match state.save_to_path(&path) {
            Ok(()) => done(&state, true),
            Err(message) => {
                if let Some(window) = state.window.upgrade() {
                    show_error(
                        &window,
                        "Не удалось сохранить файл",
                        &format!("{}\n\n{message}", path.display()),
                    );
                }
                done(&state, false);
            }
        }
    } else {
        save_as_dialog(state, done);
    }
}

fn save_as_dialog(state: Rc<WindowState>, done: SavedCallback) {
    let Some(window) = state.window.upgrade() else {
        done(&state, false);
        return;
    };

    let dialog = gtk::FileDialog::builder()
        .title("Сохранить как")
        .modal(true)
        .build();
    let (filters, text_filter) = file_filters();
    dialog.set_filters(Some(&filters));
    dialog.set_default_filter(Some(&text_filter));

    let initial_name = state
        .doc
        .borrow()
        .path
        .as_ref()
        .and_then(|path| path.file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| format!("{UNTITLED_NAME}.txt"));
    dialog.set_initial_name(Some(&initial_name));
    dialog.set_initial_folder(Some(&gio::File::for_path(initial_folder(&state))));

    dialog.save(
        Some(&window),
        None::<&gio::Cancellable>,
        move |result| match result {
            Ok(file) => match file.path() {
                Some(path) => match state.save_to_path(&path) {
                    Ok(()) => done(&state, true),
                    Err(message) => {
                        if let Some(window) = state.window.upgrade() {
                            show_error(
                                &window,
                                "Не удалось сохранить файл",
                                &format!("{}\n\n{message}", path.display()),
                            );
                        }
                        done(&state, false);
                    }
                },
                None => {
                    if let Some(window) = state.window.upgrade() {
                        show_error(
                            &window,
                            "Не удалось сохранить файл",
                            "Поддерживается сохранение только локальных файлов.",
                        );
                    }
                    done(&state, false);
                }
            },
            Err(error) => {
                if !dialog_cancelled(&error) {
                    if let Some(window) = state.window.upgrade() {
                        show_error(&window, "Не удалось сохранить файл", &error.to_string());
                    }
                }
                done(&state, false);
            }
        },
    );
}

fn show_error(window: &gtk::ApplicationWindow, message: &str, detail: &str) {
    let dialog = gtk::AlertDialog::builder()
        .modal(true)
        .message(message)
        .detail(detail)
        .buttons(["Закрыть"])
        .default_button(0)
        .cancel_button(0)
        .build();
    dialog.choose(Some(window), None::<&gio::Cancellable>, |_| {});
}

#[cfg(test)]
mod tests {
    use super::scroll_target_value;
    use gtk::gdk;

    #[test]
    fn wheel_scroll_uses_page_step_and_clamps() {
        let step = 600.0_f64.powf(2.0 / 3.0);
        let down = scroll_target_value(0.0, 0.0, 1000.0, 600.0, 1.0, gdk::ScrollUnit::Wheel);
        assert!((down - step).abs() < 1e-9);

        let top = scroll_target_value(10.0, 0.0, 1000.0, 600.0, -1.0, gdk::ScrollUnit::Wheel);
        assert_eq!(top, 0.0);

        let bottom = scroll_target_value(390.0, 0.0, 1000.0, 600.0, 5.0, gdk::ScrollUnit::Wheel);
        assert_eq!(bottom, 400.0);
    }

    #[test]
    fn touchpad_scroll_uses_smooth_factor() {
        let value = scroll_target_value(20.0, 0.0, 1000.0, 600.0, 2.0, gdk::ScrollUnit::Surface);
        assert_eq!(value, 25.0);
    }
}
