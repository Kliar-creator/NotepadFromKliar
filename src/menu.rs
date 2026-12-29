//! Меню приложения. Все пункты вызывают действия окна (`win.*`).

use gtk::gio;
use gtk::glib::prelude::ToVariant;

use crate::document::{NewlineStyle, TextEncoding};

const ENCODING_ACTION: &str = "win.encoding";
const NEWLINE_ACTION: &str = "win.line-ending";

fn item(label: &str, action: &str) -> gio::MenuItem {
    gio::MenuItem::new(Some(label), Some(action))
}

fn target_item(label: &str, action: &str, target: &str) -> gio::MenuItem {
    let menu_item = gio::MenuItem::new(Some(label), None);
    menu_item.set_action_and_target_value(Some(action), Some(&target.to_variant()));
    menu_item
}

fn section(items: &[gio::MenuItem]) -> gio::Menu {
    let menu = gio::Menu::new();
    for menu_item in items {
        menu.append_item(menu_item);
    }
    menu
}

fn file_menu() -> gio::Menu {
    let menu = gio::Menu::new();
    menu.append_section(
        None,
        &section(&[
            item("Новое окно", "win.new-window"),
            item("Открыть…", "win.open"),
        ]),
    );
    menu.append_section(
        None,
        &section(&[
            item("Сохранить", "win.save"),
            item("Сохранить как…", "win.save-as"),
        ]),
    );
    menu.append_section(None, &section(&[item("Закрыть окно", "win.close")]));
    menu
}

fn edit_menu() -> gio::Menu {
    let menu = gio::Menu::new();
    menu.append_section(
        None,
        &section(&[item("Отменить", "win.undo"), item("Повторить", "win.redo")]),
    );
    menu.append_section(
        None,
        &section(&[
            item("Вырезать", "win.cut"),
            item("Копировать", "win.copy"),
            item("Вставить", "win.paste"),
            item("Удалить", "win.delete"),
        ]),
    );
    menu.append_section(
        None,
        &section(&[
            item("Найти…", "win.find"),
            item("Заменить…", "win.replace"),
            item("Найти далее", "win.find-next"),
        ]),
    );
    menu.append_section(
        None,
        &section(&[
            item("Выделить всё", "win.select-all"),
            item("Время и дата", "win.insert-date"),
        ]),
    );
    menu
}

fn format_menu() -> gio::Menu {
    let encoding_menu = gio::Menu::new();
    for encoding in TextEncoding::ALL {
        encoding_menu.append_item(&target_item(
            encoding.menu_label(),
            ENCODING_ACTION,
            encoding.id(),
        ));
    }

    let newline_menu = gio::Menu::new();
    for style in NewlineStyle::ALL {
        newline_menu.append_item(&target_item(style.label(), NEWLINE_ACTION, style.id()));
    }

    let menu = gio::Menu::new();
    menu.append_section(
        None,
        &section(&[item("Перенос по словам", "win.word-wrap")]),
    );

    let submenus = gio::Menu::new();
    submenus.append_submenu(Some("Кодировка"), &encoding_menu);
    submenus.append_submenu(Some("Концы строк"), &newline_menu);
    menu.append_section(None, &submenus);
    menu
}

fn view_menu() -> gio::Menu {
    let menu = gio::Menu::new();
    menu.append_section(
        None,
        &section(&[
            item("Увеличить", "win.zoom-in"),
            item("Уменьшить", "win.zoom-out"),
            item("Обычный масштаб", "win.zoom-reset"),
        ]),
    );
    menu.append_section(
        None,
        &section(&[
            item("Подсветка синтаксиса", "win.syntax-highlighting"),
            item("Строка состояния", "win.show-status"),
            item("Полноэкранный режим", "win.fullscreen"),
        ]),
    );
    menu
}

fn help_menu() -> gio::Menu {
    let menu = gio::Menu::new();
    menu.append(Some("О программе Notepad from Kliar"), Some("win.about"));
    menu
}

/// Собирает модель для `gtk::PopoverMenuBar`.
pub fn build() -> gio::Menu {
    let menubar = gio::Menu::new();
    menubar.append_submenu(Some("Файл"), &file_menu());
    menubar.append_submenu(Some("Правка"), &edit_menu());
    menubar.append_submenu(Some("Формат"), &format_menu());
    menubar.append_submenu(Some("Вид"), &view_menu());
    menubar.append_submenu(Some("Справка"), &help_menu());
    menubar
}
