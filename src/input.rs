//! Однострочное текстовое поле на основе `GtkTextView`.
//!
//! Стандартные `GtkEntry`/`GtkSearchEntry` используют внутренний `GtkText`,
//! который публикует выделение в PRIMARY selection. В некоторых
//! Wayland-сессиях (KWin/Plasma) композитор немедленно отменяет источник
//! PRIMARY selection, из-за чего выделение в поле тут же сбрасывается
//! (ломаются Ctrl+A, выделение мышью и замена выделенного текста).
//! Собственное поле на `GtkTextView` позволяет отключить публикацию в
//! PRIMARY selection и сохранить полноценную работу с выделением.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk::accessible::Property;
use gtk::gdk;
use gtk::glib;
use gtk::prelude::*;

/// Отключает публикацию выделения `GtkTextBuffer` в PRIMARY selection
/// (X11/Wayland primary clipboard). Обычный буфер обмена (Ctrl+C/Ctrl+V)
/// продолжает работать.
///
/// `GtkTextView` добавляет PRIMARY clipboard к буферу при realize и удаляет
/// при unrealize. Чтобы при уничтожении окна не возникало предупреждение
/// о повторном удалении, перед закрытием вызывается [`Self::reattach`].
#[derive(Clone)]
pub struct PrimarySelectionGuard {
    buffer: gtk::TextBuffer,
    view: gtk::TextView,
    removed: Rc<Cell<bool>>,
}

impl PrimarySelectionGuard {
    pub fn new(buffer: &gtk::TextBuffer, view: &gtk::TextView) -> Self {
        let guard = Self {
            buffer: buffer.clone(),
            view: view.clone(),
            removed: Rc::new(Cell::new(false)),
        };
        let removed = guard.removed.clone();
        let buffer = guard.buffer.clone();
        guard.view.connect_realize(move |view| {
            let clipboard = view.primary_clipboard();
            buffer.remove_selection_clipboard(&clipboard);
            removed.set(true);
        });
        guard
    }

    /// Возвращает PRIMARY clipboard буферу перед закрытием окна, чтобы
    /// `GtkTextView` при unrealize штатно удалил его сам.
    pub fn reattach(&self) {
        if self.removed.get() && self.view.is_realized() {
            let clipboard = self.view.primary_clipboard();
            self.buffer.add_selection_clipboard(&clipboard);
            self.removed.set(false);
        }
    }
}

#[derive(Default)]
struct Handlers {
    activate: Option<Box<dyn Fn(bool)>>,
    escape: Option<Box<dyn Fn()>>,
    find_next: Option<Box<dyn Fn(bool)>>,
}

/// Однострочное поле ввода: `GtkTextView` с подсказкой-плейсхолдером.
#[derive(Clone)]
pub struct PlainEntry {
    root: gtk::Overlay,
    view: gtk::TextView,
    buffer: gtk::TextBuffer,
    primary_guard: PrimarySelectionGuard,
    handlers: Rc<RefCell<Handlers>>,
}

impl PlainEntry {
    pub fn new(placeholder_text: &str, tooltip: &str) -> Self {
        let buffer = gtk::TextBuffer::new(None);
        let view = gtk::TextView::builder()
            .buffer(&buffer)
            .wrap_mode(gtk::WrapMode::None)
            .accepts_tab(false)
            .cursor_visible(true)
            .left_margin(0)
            .right_margin(0)
            .top_margin(0)
            .bottom_margin(0)
            .pixels_above_lines(0)
            .pixels_below_lines(0)
            .build();
        view.set_hexpand(true);
        view.set_valign(gtk::Align::Fill);
        view.update_property(&[Property::Label(tooltip)]);

        let primary_guard = PrimarySelectionGuard::new(&buffer, &view);

        let placeholder = gtk::Label::new(Some(placeholder_text));
        placeholder.add_css_class("nfk-input-placeholder");
        placeholder.set_halign(gtk::Align::Start);
        placeholder.set_valign(gtk::Align::Center);
        placeholder.set_can_target(false);
        placeholder.set_single_line_mode(true);
        placeholder.set_ellipsize(gtk::pango::EllipsizeMode::End);

        let root = gtk::Overlay::new();
        root.add_css_class("nfk-input");
        root.set_hexpand(true);
        root.set_tooltip_text(Some(tooltip));
        root.set_child(Some(&view));
        root.add_overlay(&placeholder);

        let focus_controller = gtk::EventControllerFocus::new();
        {
            let root_focus = root.clone();
            focus_controller.connect_enter(move |_| {
                root_focus.add_css_class("nfk-input-focused");
            });
        }
        {
            let root_focus = root.clone();
            focus_controller.connect_leave(move |_| {
                root_focus.remove_css_class("nfk-input-focused");
            });
        }
        view.add_controller(focus_controller);

        // Приводим вставленный многострочный текст к одной строке.
        let sanitizing = Rc::new(Cell::new(false));
        {
            let sanitizing = sanitizing.clone();
            let placeholder = placeholder.clone();
            buffer.connect_changed(move |buf| {
                if !sanitizing.get() {
                    let text = buf.text(&buf.start_iter(), &buf.end_iter(), true);
                    if text.contains(['\n', '\r']) {
                        sanitizing.set(true);
                        let insert_offset = buf.iter_at_mark(&buf.get_insert()).offset();
                        let cleaned: String = text
                            .chars()
                            .map(|ch| if ch == '\n' || ch == '\r' { ' ' } else { ch })
                            .collect();
                        buf.set_text(&cleaned);
                        let offset = insert_offset.min(cleaned.chars().count() as i32);
                        buf.place_cursor(&buf.iter_at_offset(offset));
                        sanitizing.set(false);
                    }
                }
                if !sanitizing.get() {
                    let text = buf.text(&buf.start_iter(), &buf.end_iter(), true);
                    placeholder.set_visible(text.is_empty());
                }
            });
        }

        let handlers: Rc<RefCell<Handlers>> = Rc::new(RefCell::new(Handlers::default()));
        let controller = gtk::EventControllerKey::new();
        controller.set_propagation_phase(gtk::PropagationPhase::Capture);
        {
            let handlers = handlers.clone();
            let view_for_keys = view.clone();
            controller.connect_key_pressed(move |_, keyval, _, modifiers| {
                let shift = modifiers.contains(gdk::ModifierType::SHIFT_MASK);
                match keyval {
                    gdk::Key::Return | gdk::Key::KP_Enter | gdk::Key::ISO_Enter => {
                        if let Some(handler) = handlers.borrow().activate.as_ref() {
                            handler(shift);
                        }
                        glib::Propagation::Stop
                    }
                    gdk::Key::Escape => {
                        if let Some(handler) = handlers.borrow().escape.as_ref() {
                            handler();
                        }
                        glib::Propagation::Stop
                    }
                    gdk::Key::F3 => {
                        if let Some(handler) = handlers.borrow().find_next.as_ref() {
                            handler(shift);
                        }
                        glib::Propagation::Stop
                    }
                    gdk::Key::Tab | gdk::Key::KP_Tab | gdk::Key::ISO_Left_Tab => {
                        let direction = if shift {
                            gtk::DirectionType::TabBackward
                        } else {
                            gtk::DirectionType::TabForward
                        };
                        if view_for_keys.child_focus(direction) {
                            glib::Propagation::Stop
                        } else {
                            glib::Propagation::Proceed
                        }
                    }
                    // В однострочном поле стрелки вверх/вниз и PageUp/PageDown
                    // не должны перемещать курсор по строкам.
                    gdk::Key::Up
                    | gdk::Key::Down
                    | gdk::Key::KP_Up
                    | gdk::Key::KP_Down
                    | gdk::Key::Page_Up
                    | gdk::Key::Page_Down => glib::Propagation::Stop,
                    _ => glib::Propagation::Proceed,
                }
            });
        }
        view.add_controller(controller);

        Self {
            root,
            view,
            buffer,
            primary_guard,
            handlers,
        }
    }

    /// Корневой виджет поля (для размещения в контейнере и проверки фокуса).
    pub fn root(&self) -> &gtk::Overlay {
        &self.root
    }

    pub fn text(&self) -> String {
        self.buffer
            .text(&self.buffer.start_iter(), &self.buffer.end_iter(), true)
            .to_string()
    }

    pub fn set_text(&self, text: &str) {
        self.buffer.set_text(text);
        let end = self.buffer.end_iter();
        self.buffer.place_cursor(&end);
    }

    pub fn grab_focus(&self) -> bool {
        self.view.grab_focus()
    }

    pub fn select_all(&self) {
        let start = self.buffer.start_iter();
        let end = self.buffer.end_iter();
        self.buffer.select_range(&start, &end);
    }

    pub fn reattach_primary_selection(&self) {
        self.primary_guard.reattach();
    }

    /// Вызывается при изменении текста в поле.
    pub fn connect_changed<F>(&self, f: F)
    where
        F: Fn(&Self) + 'static,
    {
        let this = self.clone();
        let f = Rc::new(f);
        self.buffer.connect_changed(move |_| f(&this));
    }

    /// Вызывается по Enter; аргумент — была ли нажата Shift.
    pub fn connect_activate<F>(&self, f: F)
    where
        F: Fn(bool) + 'static,
    {
        self.handlers.borrow_mut().activate = Some(Box::new(f));
    }

    /// Вызывается по Escape.
    pub fn connect_escape<F>(&self, f: F)
    where
        F: Fn() + 'static,
    {
        self.handlers.borrow_mut().escape = Some(Box::new(f));
    }

    /// Вызывается по F3; аргумент — была ли нажата Shift.
    pub fn connect_find_next<F>(&self, f: F)
    where
        F: Fn(bool) + 'static,
    {
        self.handlers.borrow_mut().find_next = Some(Box::new(f));
    }
}
