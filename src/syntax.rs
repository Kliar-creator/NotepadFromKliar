//! Лёгкая подсветка синтаксиса кода и конфигурационных файлов.
//!
//! Токенизатор не зависит от GTK и покрыт тестами. GTK-часть создаёт
//! `TextTag` для каждого вида токена и применяет их к `GtkTextBuffer`.
//! Подсветка не добавляет внешних зависимостей и работает для файлов
//! размером до [`MAX_HIGHLIGHT_BYTES`].

use std::path::Path;

use gtk::pango;
use gtk::prelude::*;

/// Файлы больше этого размера не подсвечиваются, чтобы редактор не тормозил.
pub const MAX_HIGHLIGHT_BYTES: usize = 2 * 1024 * 1024;

/// Вид токена. Каждому виду соответствует один `TextTag`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenKind {
    Keyword,
    Type,
    Constant,
    String,
    Comment,
    Number,
    Function,
    Property,
    Attribute,
    Tag,
    Variable,
    Heading,
    Preprocessor,
}

impl TokenKind {
    pub const ALL: [TokenKind; 13] = [
        TokenKind::Keyword,
        TokenKind::Type,
        TokenKind::Constant,
        TokenKind::String,
        TokenKind::Comment,
        TokenKind::Number,
        TokenKind::Function,
        TokenKind::Property,
        TokenKind::Attribute,
        TokenKind::Tag,
        TokenKind::Variable,
        TokenKind::Heading,
        TokenKind::Preprocessor,
    ];

    /// Имя `TextTag` в таблице тегов буфера.
    pub fn tag_name(self) -> &'static str {
        match self {
            TokenKind::Keyword => "nfk-syntax-keyword",
            TokenKind::Type => "nfk-syntax-type",
            TokenKind::Constant => "nfk-syntax-constant",
            TokenKind::String => "nfk-syntax-string",
            TokenKind::Comment => "nfk-syntax-comment",
            TokenKind::Number => "nfk-syntax-number",
            TokenKind::Function => "nfk-syntax-function",
            TokenKind::Property => "nfk-syntax-property",
            TokenKind::Attribute => "nfk-syntax-attribute",
            TokenKind::Tag => "nfk-syntax-tag",
            TokenKind::Variable => "nfk-syntax-variable",
            TokenKind::Heading => "nfk-syntax-heading",
            TokenKind::Preprocessor => "nfk-syntax-preprocessor",
        }
    }
}

/// Поддерживаемые языки и форматы конфигурации.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Rust,
    C,
    Cpp,
    Python,
    JavaScript,
    TypeScript,
    Json,
    Toml,
    Yaml,
    Ini,
    Shell,
    Html,
    Xml,
    Css,
    Sql,
    Java,
    Markdown,
    Go,
    Php,
    Batch,
    PowerShell,
    Tex,
    Rst,
    Makefile,
}

impl Language {
    /// Определяет язык по имени файла (расширению или специальным именам).
    pub fn from_path(path: &Path) -> Option<Self> {
        let name = path.file_name()?.to_string_lossy().to_ascii_lowercase();

        let by_name = match name.as_str() {
            "makefile" | "gnumakefile" | "bsdmakefile" => Some(Language::Makefile),
            ".bashrc" | ".bash_profile" | ".bash_login" | ".bash_aliases" | ".profile"
            | ".zshrc" | ".zprofile" | ".zshenv" => Some(Language::Shell),
            ".gitconfig" | ".editorconfig" | ".npmrc" | ".env" => Some(Language::Ini),
            _ => None,
        };
        if by_name.is_some() {
            return by_name;
        }

        let ext = path.extension()?.to_string_lossy().to_ascii_lowercase();
        let language = match ext.as_str() {
            "rs" => Language::Rust,
            "c" | "h" => Language::C,
            "cpp" | "cxx" | "cc" | "hpp" | "hxx" | "hh" | "ino" => Language::Cpp,
            "py" | "pyw" | "pyi" => Language::Python,
            "js" | "mjs" | "cjs" | "jsx" => Language::JavaScript,
            "ts" | "mts" | "cts" | "tsx" => Language::TypeScript,
            "json" | "jsonc" => Language::Json,
            "toml" => Language::Toml,
            "yaml" | "yml" => Language::Yaml,
            "ini" | "cfg" | "conf" | "properties" | "desktop" | "service" | "env" | "gitconfig"
            | "editorconfig" | "npmrc" => Language::Ini,
            "sh" | "bash" | "zsh" | "ksh" | "dash" | "ash" | "fish" => Language::Shell,
            "html" | "htm" | "xhtml" | "vue" => Language::Html,
            "xml" | "svg" | "xsl" | "xslt" | "xsd" | "plist" | "ui" | "glade" | "xaml"
            | "csproj" | "vcxproj" => Language::Xml,
            "css" | "scss" | "sass" | "less" | "qss" => Language::Css,
            "sql" => Language::Sql,
            "java" => Language::Java,
            "md" | "markdown" | "mdown" | "mkd" => Language::Markdown,
            "go" => Language::Go,
            "php" | "phtml" => Language::Php,
            "bat" | "cmd" => Language::Batch,
            "ps1" | "psm1" | "psd1" => Language::PowerShell,
            "tex" | "latex" | "ltx" | "sty" | "cls" => Language::Tex,
            "rst" => Language::Rst,
            "mk" | "mak" => Language::Makefile,
            _ => return None,
        };
        Some(language)
    }

    /// Короткое название для строки состояния.
    pub fn label(self) -> &'static str {
        match self {
            Language::Rust => "Rust",
            Language::C => "C",
            Language::Cpp => "C++",
            Language::Python => "Python",
            Language::JavaScript => "JavaScript",
            Language::TypeScript => "TypeScript",
            Language::Json => "JSON",
            Language::Toml => "TOML",
            Language::Yaml => "YAML",
            Language::Ini => "INI",
            Language::Shell => "Shell",
            Language::Html => "HTML",
            Language::Xml => "XML",
            Language::Css => "CSS",
            Language::Sql => "SQL",
            Language::Java => "Java",
            Language::Markdown => "Markdown",
            Language::Go => "Go",
            Language::Php => "PHP",
            Language::Batch => "Batch",
            Language::PowerShell => "PowerShell",
            Language::Tex => "TeX",
            Language::Rst => "reStructuredText",
            Language::Makefile => "Makefile",
        }
    }
}

/// Токен в координатах `GtkTextBuffer` (смещения в символах, не в байтах).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Token {
    pub start: usize,
    pub end: usize,
    pub kind: TokenKind,
}

// ============================================================================
// Сканер и описание языков
// ============================================================================

struct Scanner<'a> {
    text: &'a str,
    bytes: &'a [u8],
    pos: usize,
    char_pos: usize,
    line_start: usize,
}

impl<'a> Scanner<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            text,
            bytes: text.as_bytes(),
            pos: 0,
            char_pos: 0,
            line_start: 0,
        }
    }

    fn line_prefix(&self) -> &str {
        &self.text[self.line_start..self.pos]
    }

    fn eof(&self) -> bool {
        self.pos >= self.bytes.len()
    }

    fn peek(&self) -> Option<char> {
        self.text.get(self.pos..)?.chars().next()
    }

    fn starts_with(&self, s: &str) -> bool {
        self.text[self.pos..].starts_with(s)
    }

    fn bump(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += ch.len_utf8();
        self.char_pos += 1;
        if ch == '\n' {
            self.line_start = self.pos;
        }
        Some(ch)
    }

    /// Пропускает `n` байт (только для ASCII-последовательностей на границе символа).
    fn skip_bytes(&mut self, n: usize) {
        let end = (self.pos + n).min(self.bytes.len());
        if let Some(rel) = self.text[self.pos..end].rfind('\n') {
            self.line_start = self.pos + rel + 1;
        }
        self.char_pos += self.text[self.pos..end].chars().count();
        self.pos = end;
    }

    fn skip_str(&mut self, s: &str) {
        if self.starts_with(s) {
            self.skip_bytes(s.len());
        }
    }
}

fn push_token(tokens: &mut Vec<Token>, kind: TokenKind, start: usize, end: usize) {
    if end > start {
        tokens.push(Token { start, end, kind });
    }
}

#[derive(Clone, Copy)]
struct StringRule {
    open: &'static str,
    close: &'static str,
    multiline: bool,
    /// Символ экранирования (`b'\\'`, ``b'`'``) или 0.
    escape: u8,
    /// Удвоенная кавычка — экранирование (SQL, PowerShell).
    doubled: bool,
}

const fn rule(
    open: &'static str,
    close: &'static str,
    multiline: bool,
    escape: u8,
    doubled: bool,
) -> StringRule {
    StringRule {
        open,
        close,
        multiline,
        escape,
        doubled,
    }
}

const DOUBLE_STR: &[StringRule] = &[rule("\"", "\"", false, b'\\', false)];
const C_DOUBLE: &[StringRule] = &[rule("\"", "\"", false, b'\\', false)];
const JS_STRINGS: &[StringRule] = &[
    rule("`", "`", true, b'\\', false),
    rule("\"", "\"", false, b'\\', false),
    rule("'", "'", false, b'\\', false),
];
const PY_STRINGS: &[StringRule] = &[
    rule("\"\"\"", "\"\"\"", true, b'\\', false),
    rule("'''", "'''", true, b'\\', false),
    rule("\"", "\"", false, b'\\', false),
    rule("'", "'", false, b'\\', false),
];
const TOML_STRINGS: &[StringRule] = &[
    rule("\"\"\"", "\"\"\"", true, b'\\', false),
    rule("'''", "'''", true, 0, false),
    rule("\"", "\"", false, b'\\', false),
    rule("'", "'", false, 0, false),
];
const YAML_STRINGS: &[StringRule] = &[
    rule("\"", "\"", false, b'\\', false),
    rule("'", "'", false, 0, true),
];
const JSON_STRINGS: &[StringRule] = &[rule("\"", "\"", false, b'\\', false)];
const CSS_STRINGS: &[StringRule] = &[
    rule("\"", "\"", false, b'\\', false),
    rule("'", "'", false, b'\\', false),
];
const SHELL_STRINGS: &[StringRule] = &[
    rule("\"", "\"", true, b'\\', false),
    rule("'", "'", true, 0, false),
    rule("`", "`", true, b'\\', false),
];
const SQL_STRINGS: &[StringRule] = &[
    rule("'", "'", true, 0, true),
    rule("\"", "\"", true, 0, true),
];
const JAVA_STRINGS: &[StringRule] = &[
    rule("\"\"\"", "\"\"\"", true, b'\\', false),
    rule("\"", "\"", false, b'\\', false),
];
const GO_STRINGS: &[StringRule] = &[
    rule("`", "`", true, 0, false),
    rule("\"", "\"", false, b'\\', false),
];
const PHP_STRINGS: &[StringRule] = &[
    rule("`", "`", true, b'\\', false),
    rule("\"", "\"", true, b'\\', false),
    rule("'", "'", true, b'\\', false),
];
const POWERSHELL_STRINGS: &[StringRule] = &[
    rule("\"", "\"", true, b'`', false),
    rule("'", "'", true, 0, true),
];
const BATCH_STRINGS: &[StringRule] = &[rule("\"", "\"", false, 0, false)];
const MAKE_STRINGS: &[StringRule] = &[
    rule("\"", "\"", false, b'\\', false),
    rule("'", "'", false, b'\\', false),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum KeyStyle {
    None,
    Json,
    Ini,
    Toml,
    Yaml,
    Css,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum VarStyle {
    None,
    Dollar,
    Percent,
}

struct Spec {
    keywords: &'static [&'static str],
    types: &'static [&'static str],
    constants: &'static [&'static str],
    case_insensitive: bool,
    line_comments: &'static [&'static str],
    word_comments: &'static [&'static str],
    block_comment: Option<(&'static str, &'static str)>,
    nested_comments: bool,
    strings: &'static [StringRule],
    single_quote_char: bool,
    hash_needs_space: bool,
    config_comments_line_start: bool,
    key_style: KeyStyle,
    keys_allow_indent: bool,
    var_style: VarStyle,
    c_preprocessor: bool,
    rust_syntax: bool,
    function_calls: bool,
    decorators: bool,
    css_colors: bool,
    quote_boundary: bool,
    tex_commands: bool,
}

impl Spec {
    fn new() -> Self {
        Self {
            keywords: &[],
            types: &[],
            constants: &[],
            case_insensitive: false,
            line_comments: &[],
            word_comments: &[],
            block_comment: None,
            nested_comments: false,
            strings: &[],
            single_quote_char: false,
            hash_needs_space: false,
            config_comments_line_start: false,
            key_style: KeyStyle::None,
            keys_allow_indent: true,
            var_style: VarStyle::None,
            c_preprocessor: false,
            rust_syntax: false,
            function_calls: false,
            decorators: false,
            css_colors: false,
            quote_boundary: false,
            tex_commands: false,
        }
    }
}

fn make_spec(language: Language) -> Spec {
    let mut s = Spec::new();
    match language {
        Language::Rust => {
            s.keywords = RUST_KEYWORDS;
            s.types = RUST_TYPES;
            s.constants = &["true", "false"];
            s.line_comments = &["//"];
            s.block_comment = Some(("/*", "*/"));
            s.nested_comments = true;
            s.strings = DOUBLE_STR;
            s.rust_syntax = true;
            s.function_calls = true;
        }
        Language::C => {
            s.keywords = C_KEYWORDS;
            s.types = C_TYPES;
            s.constants = &["NULL", "true", "false"];
            s.line_comments = &["//"];
            s.block_comment = Some(("/*", "*/"));
            s.strings = C_DOUBLE;
            s.single_quote_char = true;
            s.c_preprocessor = true;
            s.function_calls = true;
        }
        Language::Cpp => {
            s.keywords = CPP_KEYWORDS;
            s.types = CPP_TYPES;
            s.constants = &["NULL", "nullptr", "true", "false"];
            s.line_comments = &["//"];
            s.block_comment = Some(("/*", "*/"));
            s.strings = C_DOUBLE;
            s.single_quote_char = true;
            s.c_preprocessor = true;
            s.function_calls = true;
        }
        Language::Python => {
            s.keywords = PYTHON_KEYWORDS;
            s.types = PYTHON_TYPES;
            s.constants = &["True", "False", "None", "NotImplemented", "Ellipsis"];
            s.line_comments = &["#"];
            s.strings = PY_STRINGS;
            s.function_calls = true;
            s.decorators = true;
        }
        Language::JavaScript => {
            s.keywords = JS_KEYWORDS;
            s.types = JS_TYPES;
            s.constants = &["true", "false", "null", "undefined", "NaN", "Infinity"];
            s.line_comments = &["//"];
            s.block_comment = Some(("/*", "*/"));
            s.strings = JS_STRINGS;
            s.function_calls = true;
            s.decorators = true;
        }
        Language::TypeScript => {
            s.keywords = TS_KEYWORDS;
            s.types = TS_TYPES;
            s.constants = &["true", "false", "null", "undefined", "NaN", "Infinity"];
            s.line_comments = &["//"];
            s.block_comment = Some(("/*", "*/"));
            s.strings = JS_STRINGS;
            s.function_calls = true;
            s.decorators = true;
        }
        Language::Json => {
            s.key_style = KeyStyle::Json;
            s.constants = &["true", "false", "null"];
            s.line_comments = &["//"];
            s.block_comment = Some(("/*", "*/"));
            s.strings = JSON_STRINGS;
        }
        Language::Toml => {
            s.key_style = KeyStyle::Toml;
            s.constants = &["true", "false"];
            s.line_comments = &["#"];
            s.strings = TOML_STRINGS;
        }
        Language::Yaml => {
            s.key_style = KeyStyle::Yaml;
            s.case_insensitive = true;
            s.constants = &["true", "false", "null", "yes", "no", "on", "off"];
            s.line_comments = &["#"];
            s.hash_needs_space = true;
            s.strings = YAML_STRINGS;
            s.quote_boundary = true;
        }
        Language::Ini => {
            s.key_style = KeyStyle::Ini;
            s.case_insensitive = true;
            s.constants = &["true", "false", "yes", "no", "on", "off", "null", "none"];
            s.line_comments = &["#", ";", "!"];
            s.config_comments_line_start = true;
        }
        Language::Shell => {
            s.keywords = SHELL_KEYWORDS;
            s.line_comments = &["#"];
            s.hash_needs_space = true;
            s.strings = SHELL_STRINGS;
            s.var_style = VarStyle::Dollar;
        }
        Language::Html | Language::Xml => unreachable!("разметка обрабатывается отдельно"),
        Language::Css => {
            s.line_comments = &["//"];
            s.block_comment = Some(("/*", "*/"));
            s.strings = CSS_STRINGS;
            s.key_style = KeyStyle::Css;
            s.css_colors = true;
        }
        Language::Sql => {
            s.keywords = SQL_KEYWORDS;
            s.types = SQL_TYPES;
            s.constants = &["null", "true", "false", "unknown"];
            s.case_insensitive = true;
            s.line_comments = &["--"];
            s.block_comment = Some(("/*", "*/"));
            s.strings = SQL_STRINGS;
            s.function_calls = true;
        }
        Language::Java => {
            s.keywords = JAVA_KEYWORDS;
            s.types = JAVA_TYPES;
            s.constants = &["true", "false", "null"];
            s.line_comments = &["//"];
            s.block_comment = Some(("/*", "*/"));
            s.strings = JAVA_STRINGS;
            s.single_quote_char = true;
            s.function_calls = true;
            s.decorators = true;
        }
        Language::Markdown | Language::Rst => unreachable!("разметка обрабатывается отдельно"),
        Language::Go => {
            s.keywords = GO_KEYWORDS;
            s.types = GO_TYPES;
            s.constants = &["true", "false", "nil", "iota"];
            s.line_comments = &["//"];
            s.block_comment = Some(("/*", "*/"));
            s.strings = GO_STRINGS;
            s.single_quote_char = true;
            s.function_calls = true;
        }
        Language::Php => {
            s.keywords = PHP_KEYWORDS;
            s.types = PHP_TYPES;
            s.constants = &["true", "false", "null"];
            s.case_insensitive = true;
            s.line_comments = &["//", "#"];
            s.block_comment = Some(("/*", "*/"));
            s.strings = PHP_STRINGS;
            s.var_style = VarStyle::Dollar;
            s.function_calls = true;
        }
        Language::Batch => {
            s.keywords = BATCH_KEYWORDS;
            s.constants = &["errorlevel", "exist", "defined", "not"];
            s.case_insensitive = true;
            s.line_comments = &["::"];
            s.word_comments = &["rem"];
            s.strings = BATCH_STRINGS;
            s.var_style = VarStyle::Percent;
        }
        Language::PowerShell => {
            s.keywords = POWERSHELL_KEYWORDS;
            s.types = POWERSHELL_TYPES;
            s.constants = &["true", "false", "null"];
            s.case_insensitive = true;
            s.line_comments = &["#"];
            s.block_comment = Some(("<#", "#>"));
            s.strings = POWERSHELL_STRINGS;
            s.var_style = VarStyle::Dollar;
            s.function_calls = true;
        }
        Language::Tex => {
            s.line_comments = &["%"];
            s.tex_commands = true;
        }
        Language::Makefile => {
            s.keywords = MAKE_KEYWORDS;
            s.line_comments = &["#"];
            s.key_style = KeyStyle::Ini;
            s.keys_allow_indent = false;
            s.strings = MAKE_STRINGS;
            s.var_style = VarStyle::Dollar;
        }
    }
    s
}

fn in_words(list: &[&str], word: &str, case_insensitive: bool) -> bool {
    list.iter().any(|candidate| {
        if case_insensitive {
            candidate.eq_ignore_ascii_case(word)
        } else {
            *candidate == word
        }
    })
}

fn is_ident_start(ch: char) -> bool {
    ch.is_alphabetic() || ch == '_'
}

fn is_ident_continue(ch: char, allow_hyphen: bool) -> bool {
    ch.is_alphanumeric() || ch == '_' || (allow_hyphen && ch == '-')
}

fn prev_char(text: &str, pos: usize) -> Option<char> {
    text[..pos].chars().next_back()
}

fn line_prefix_ok(prefix: &str, allow_indent: bool, allow_list_markers: bool) -> bool {
    if !allow_indent {
        return prefix.is_empty();
    }
    if prefix.chars().all(|ch| ch == ' ' || ch == '\t') {
        return true;
    }
    if !allow_list_markers {
        return false;
    }
    // YAML: ключи могут идти после маркеров списка «- ».
    let mut rest = prefix;
    loop {
        rest = rest.trim_start_matches([' ', '\t']);
        if let Some(after) = rest.strip_prefix("- ") {
            rest = after;
        } else {
            break;
        }
    }
    rest.chars().all(|ch| ch == ' ' || ch == '\t')
}

fn hash_boundary(text: &str, pos: usize) -> bool {
    prev_char(text, pos).is_none_or(|ch| ch.is_whitespace() || ";(){}|&".contains(ch))
}

fn quote_boundary(text: &str, pos: usize) -> bool {
    prev_char(text, pos).is_none_or(|ch| ch.is_whitespace() || ":=,[]{}>-?".contains(ch))
}

fn decorator_boundary(text: &str, pos: usize) -> bool {
    prev_char(text, pos).is_none_or(|ch| ch.is_whitespace() || "({[;,=".contains(ch))
}

fn match_word_comment(rest: &str, words: &[&str]) -> Option<usize> {
    for word in words {
        if rest.len() >= word.len() && rest[..word.len()].eq_ignore_ascii_case(word) {
            let next = rest[word.len()..].chars().next();
            if next.is_none_or(|ch| ch.is_whitespace() || ch == ':') {
                return Some(word.len());
            }
        }
    }
    None
}

// ============================================================================
// Токенизатор кода и конфигурационных файлов
// ============================================================================

/// Разбивает текст на токены. Смещения — в символах (как в `GtkTextBuffer`).
pub fn tokenize(language: Language, text: &str) -> Vec<Token> {
    match language {
        Language::Html | Language::Xml => tokenize_markup(text),
        Language::Markdown => tokenize_markdown(text),
        Language::Rst => tokenize_rst(text),
        _ => tokenize_generic(&make_spec(language), text),
    }
}

fn tokenize_generic(spec: &Spec, text: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut sc = Scanner::new(text);
    let mut css_depth = 0i32;

    while let Some(ch) = sc.peek() {
        if ch.is_whitespace() {
            sc.bump();
            continue;
        }

        // Строки Rust: r"...", r#"..."#, br#"..."#, cr#"..."#.
        if spec.rust_syntax {
            if let Some((start, end)) = try_rust_raw_string(&mut sc) {
                push_token(&mut tokens, TokenKind::String, start, end);
                continue;
            }
            if ch == '\'' {
                if let Some((start, end, kind)) = try_rust_quote(&mut sc) {
                    push_token(&mut tokens, kind, start, end);
                }
                continue;
            }
        }

        // Блочный комментарий.
        if let Some((open, close)) = spec.block_comment {
            if sc.starts_with(open) {
                let start = sc.char_pos;
                sc.skip_str(open);
                let mut depth = 1usize;
                while !sc.eof() {
                    if spec.nested_comments && sc.starts_with(open) {
                        sc.skip_str(open);
                        depth += 1;
                    } else if sc.starts_with(close) {
                        sc.skip_str(close);
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    } else {
                        sc.bump();
                    }
                }
                push_token(&mut tokens, TokenKind::Comment, start, sc.char_pos);
                continue;
            }
        }

        // Однострочный комментарий.
        if let Some(prefix) = spec.line_comments.iter().find(|p| sc.starts_with(p)) {
            let allowed = match *prefix {
                "#" if spec.hash_needs_space => hash_boundary(text, sc.pos),
                ";" | "!" if spec.config_comments_line_start => {
                    line_prefix_ok(sc.line_prefix(), true, false)
                }
                _ => true,
            };
            if allowed {
                let start = sc.char_pos;
                while !sc.eof() && sc.peek() != Some('\n') {
                    sc.bump();
                }
                push_token(&mut tokens, TokenKind::Comment, start, sc.char_pos);
                continue;
            }
        }

        // Комментарии-слова (REM в batch) в начале строки.
        if !spec.word_comments.is_empty() && line_prefix_ok(sc.line_prefix(), true, false) {
            if let Some(len) = match_word_comment(&text[sc.pos..], spec.word_comments) {
                let start = sc.char_pos;
                sc.skip_bytes(len);
                while !sc.eof() && sc.peek() != Some('\n') {
                    sc.bump();
                }
                push_token(&mut tokens, TokenKind::Comment, start, sc.char_pos);
                continue;
            }
        }

        // Препроцессор C/C++.
        if spec.c_preprocessor && ch == '#' && line_prefix_ok(sc.line_prefix(), true, false) {
            let start = sc.char_pos;
            sc.bump();
            while matches!(sc.peek(), Some(' ' | '\t')) {
                sc.bump();
            }
            let word_start = sc.pos;
            if sc.peek().is_some_and(is_ident_start) {
                while sc.peek().is_some_and(|c| is_ident_continue(c, false)) {
                    sc.bump();
                }
            }
            let directive = &text[word_start..sc.pos];
            push_token(&mut tokens, TokenKind::Preprocessor, start, sc.char_pos);
            if directive == "include" || directive == "include_next" {
                let save_pos = sc.pos;
                let save_char = sc.char_pos;
                while matches!(sc.peek(), Some(' ' | '\t')) {
                    sc.bump();
                }
                if sc.peek() == Some('<') {
                    let include_start = sc.char_pos;
                    sc.bump();
                    while !sc.eof() && sc.peek() != Some('\n') && sc.peek() != Some('>') {
                        sc.bump();
                    }
                    if sc.peek() == Some('>') {
                        sc.bump();
                    }
                    push_token(&mut tokens, TokenKind::String, include_start, sc.char_pos);
                } else {
                    sc.pos = save_pos;
                    sc.char_pos = save_char;
                }
            }
            continue;
        }

        // CSS at-rules: @media, @keyframes, @import.
        if spec.key_style == KeyStyle::Css && ch == '@' {
            let after = text[sc.pos + 1..].chars().next();
            if after.is_some_and(|c| c.is_ascii_alphabetic() || c == '-') {
                let start = sc.char_pos;
                sc.bump();
                while sc
                    .peek()
                    .is_some_and(|c| c.is_ascii_alphanumeric() || c == '-')
                {
                    sc.bump();
                }
                push_token(&mut tokens, TokenKind::Keyword, start, sc.char_pos);
                continue;
            }
        }

        // Декораторы/аннотации: @override, @Component, @decorator.
        if spec.decorators && ch == '@' && decorator_boundary(text, sc.pos) {
            let after = text[sc.pos + 1..].chars().next();
            if after.is_some_and(is_ident_start) {
                let start = sc.char_pos;
                sc.bump();
                while sc.peek().is_some_and(|c| is_ident_continue(c, false)) {
                    sc.bump();
                }
                push_token(&mut tokens, TokenKind::Preprocessor, start, sc.char_pos);
                continue;
            }
        }

        // Команды TeX: \section, \frac и т. п.
        if spec.tex_commands && ch == '\\' {
            let start = sc.char_pos;
            sc.bump();
            if sc.peek().is_some_and(|c| c.is_ascii_alphabetic()) {
                while sc.peek().is_some_and(|c| c.is_ascii_alphabetic()) {
                    sc.bump();
                }
            } else if sc.peek().is_some() {
                sc.bump();
            }
            push_token(&mut tokens, TokenKind::Keyword, start, sc.char_pos);
            continue;
        }

        // Ключи в начале строки (INI, TOML, YAML, Makefile).
        if matches!(
            spec.key_style,
            KeyStyle::Ini | KeyStyle::Toml | KeyStyle::Yaml
        ) && try_line_key(&mut sc, spec, &mut tokens)
        {
            continue;
        }

        // Символьные литералы в стиле C (одинарные кавычки).
        if ch == '\'' && spec.single_quote_char {
            if let Some((start, end)) = try_char_literal(&mut sc) {
                push_token(&mut tokens, TokenKind::String, start, end);
            }
            continue;
        }

        // Строки.
        if let Some(rule) = spec.strings.iter().find(|r| {
            sc.starts_with(r.open) && (!spec.quote_boundary || quote_boundary(text, sc.pos))
        }) {
            let start = sc.char_pos;
            scan_string(&mut sc, rule);
            let mut kind = TokenKind::String;
            if spec.key_style == KeyStyle::Json {
                let mut probe = Scanner::new(&text[sc.pos..]);
                while probe.peek().is_some_and(|c| c.is_whitespace()) {
                    probe.bump();
                }
                if probe.peek() == Some(':') {
                    kind = TokenKind::Property;
                }
            }
            push_token(&mut tokens, kind, start, sc.char_pos);
            continue;
        }

        // Переменные $VAR / ${VAR} / $(...) / %VAR%.
        if (spec.var_style == VarStyle::Dollar && ch == '$')
            || (spec.var_style == VarStyle::Percent && ch == '%')
        {
            if let Some((start, end)) = scan_variable(&mut sc) {
                push_token(&mut tokens, TokenKind::Variable, start, end);
                continue;
            }
        }

        // CSS: цвета вида #fff / #1e90ff.
        if spec.css_colors && ch == '#' {
            let start = sc.pos;
            let mut len = 1usize;
            while start + len < text.len()
                && text.as_bytes()[start + len].is_ascii_hexdigit()
                && len <= 8
            {
                len += 1;
            }
            if (3..=8).contains(&(len - 1)) {
                let char_start = sc.char_pos;
                sc.skip_bytes(len);
                push_token(&mut tokens, TokenKind::Number, char_start, sc.char_pos);
                continue;
            }
        }

        // Свойства CSS: имя перед ':' внутри блока объявлений.
        if spec.key_style == KeyStyle::Css && css_depth > 0 && (ch.is_alphabetic() || ch == '-') {
            if let Some((start, end)) = try_css_property(&mut sc, text) {
                push_token(&mut tokens, TokenKind::Property, start, end);
                continue;
            }
        }

        // Числа.
        if ch.is_ascii_digit() {
            let start = sc.char_pos;
            scan_number(&mut sc);
            push_token(&mut tokens, TokenKind::Number, start, sc.char_pos);
            continue;
        }

        // Идентификаторы, ключевые слова, типы, функции.
        if is_ident_start(ch) {
            let start_byte = sc.pos;
            let start = sc.char_pos;
            while sc.peek().is_some_and(|c| is_ident_continue(c, false)) {
                sc.bump();
            }
            let word = &text[start_byte..sc.pos];
            let kind = if in_words(spec.keywords, word, spec.case_insensitive) {
                Some(TokenKind::Keyword)
            } else if in_words(spec.types, word, spec.case_insensitive) {
                Some(TokenKind::Type)
            } else if in_words(spec.constants, word, spec.case_insensitive) {
                Some(TokenKind::Constant)
            } else if spec.function_calls && next_non_space_is(text, sc.pos, '(') {
                Some(TokenKind::Function)
            } else {
                None
            };
            if let Some(kind) = kind {
                push_token(&mut tokens, kind, start, sc.char_pos);
            }
            continue;
        }

        // Скобки для отслеживания глубины CSS-блоков.
        if spec.key_style == KeyStyle::Css {
            if ch == '{' {
                css_depth += 1;
            } else if ch == '}' {
                css_depth = (css_depth - 1).max(0);
            }
        }

        sc.bump();
    }

    tokens
}

fn next_non_space_is(text: &str, mut pos: usize, expected: char) -> bool {
    while let Some(ch) = text[pos..].chars().next() {
        if ch == ' ' || ch == '\t' {
            pos += ch.len_utf8();
        } else {
            return ch == expected;
        }
    }
    false
}

fn scan_string(sc: &mut Scanner, rule: &StringRule) {
    sc.skip_str(rule.open);
    while !sc.eof() {
        if sc.starts_with(rule.close) {
            sc.skip_str(rule.close);
            if rule.doubled && sc.starts_with(rule.close) {
                sc.skip_str(rule.close);
                continue;
            }
            break;
        }
        let Some(ch) = sc.peek() else { break };
        if ch == '\n' && !rule.multiline {
            break;
        }
        if rule.escape != 0 && ch.is_ascii() && ch as u8 == rule.escape {
            sc.bump();
            if !sc.eof() {
                sc.bump();
            }
            continue;
        }
        sc.bump();
    }
}

fn scan_number(sc: &mut Scanner) {
    let first = sc.peek().unwrap_or('0');
    sc.bump();
    if first == '0' && matches!(sc.peek(), Some('x' | 'X' | 'b' | 'B' | 'o' | 'O')) {
        sc.bump();
        while sc
            .peek()
            .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            sc.bump();
        }
        return;
    }
    while sc.peek().is_some_and(|c| c.is_ascii_digit() || c == '_') {
        sc.bump();
    }
    if sc.peek() == Some('.') {
        let next = sc.text[sc.pos..].chars().nth(1);
        if next.is_some_and(|c| c.is_ascii_digit()) {
            sc.bump();
            while sc.peek().is_some_and(|c| c.is_ascii_digit() || c == '_') {
                sc.bump();
            }
        }
    }
    if matches!(sc.peek(), Some('e' | 'E')) {
        let rest = &sc.text[sc.pos..];
        let mut chars = rest.chars();
        chars.next();
        let mut consumed = 1;
        if matches!(chars.clone().next(), Some('+' | '-')) {
            chars.next();
            consumed += 1;
        }
        if chars.next().is_some_and(|c| c.is_ascii_digit()) {
            sc.skip_bytes(consumed);
            while sc.peek().is_some_and(|c| c.is_ascii_digit() || c == '_') {
                sc.bump();
            }
        }
    }
    while sc
        .peek()
        .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        sc.bump();
    }
    if sc.peek() == Some('%') {
        sc.bump();
    }
}

fn scan_variable(sc: &mut Scanner) -> Option<(usize, usize)> {
    let save_pos = sc.pos;
    let save_char = sc.char_pos;
    let opener = sc.bump()?;
    if opener == '$' {
        match sc.peek() {
            Some('{') => {
                sc.bump();
                while let Some(ch) = sc.peek() {
                    if ch == '\n' {
                        break;
                    }
                    sc.bump();
                    if ch == '}' {
                        break;
                    }
                }
            }
            Some('(') => {
                let mut depth = 0i32;
                while let Some(ch) = sc.peek() {
                    if ch == '(' {
                        depth += 1;
                    } else if ch == ')' {
                        depth -= 1;
                    }
                    sc.bump();
                    if depth == 0 {
                        break;
                    }
                }
            }
            Some(ch)
                if ch == '#'
                    || ch == '?'
                    || ch == '@'
                    || ch == '*'
                    || ch == '$'
                    || ch == '!'
                    || ch == '-'
                    || ch.is_ascii_digit() =>
            {
                sc.bump();
            }
            Some(ch) if is_ident_start(ch) => {
                while sc.peek().is_some_and(|c| is_ident_continue(c, false)) {
                    sc.bump();
                }
                // PowerShell: $env:PATH.
                while sc.peek() == Some(':') {
                    let save_pos = sc.pos;
                    let save_char = sc.char_pos;
                    sc.bump();
                    if sc.peek().is_some_and(is_ident_start) {
                        while sc.peek().is_some_and(|c| is_ident_continue(c, false)) {
                            sc.bump();
                        }
                    } else {
                        sc.pos = save_pos;
                        sc.char_pos = save_char;
                        break;
                    }
                }
            }
            _ => {
                sc.pos = save_pos;
                sc.char_pos = save_char;
                return None;
            }
        }
    } else {
        // Batch: %VAR%, %~dp0, %1, %%.
        let valid = match sc.peek() {
            Some('%') => {
                sc.bump();
                true
            }
            Some(ch) if ch.is_ascii_digit() || matches!(ch, '*' | '@' | '#') => {
                sc.bump();
                true
            }
            Some('~') => {
                while sc
                    .peek()
                    .is_some_and(|c| c.is_ascii_alphanumeric() || c == '$')
                {
                    sc.bump();
                }
                true
            }
            Some(ch) if ch.is_ascii_alphabetic() || ch == '_' => {
                while sc
                    .peek()
                    .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
                {
                    sc.bump();
                }
                if sc.peek() == Some('%') {
                    sc.bump();
                    true
                } else {
                    false
                }
            }
            _ => false,
        };
        if !valid {
            sc.pos = save_pos;
            sc.char_pos = save_char;
            return None;
        }
    }
    Some((save_char, sc.char_pos))
}

/// Читает escape-последовательность после обратной косой черты.
fn consume_escape(sc: &mut Scanner) {
    if sc.peek() != Some('\\') {
        return;
    }
    sc.bump();
    match sc.peek() {
        Some('x') => {
            sc.bump();
            for _ in 0..2 {
                if sc.peek().is_some_and(|c| c.is_ascii_hexdigit()) {
                    sc.bump();
                } else {
                    break;
                }
            }
        }
        Some('u') => {
            sc.bump();
            if sc.peek() == Some('{') {
                while let Some(ch) = sc.peek() {
                    if ch == '\n' {
                        break;
                    }
                    sc.bump();
                    if ch == '}' {
                        break;
                    }
                }
            } else {
                for _ in 0..4 {
                    if sc.peek().is_some_and(|c| c.is_ascii_hexdigit()) {
                        sc.bump();
                    } else {
                        break;
                    }
                }
            }
        }
        Some('U') => {
            sc.bump();
            for _ in 0..8 {
                if sc.peek().is_some_and(|c| c.is_ascii_hexdigit()) {
                    sc.bump();
                } else {
                    break;
                }
            }
        }
        Some('0'..='7') => {
            for _ in 0..3 {
                if sc.peek().is_some_and(|c| ('0'..='7').contains(&c)) {
                    sc.bump();
                } else {
                    break;
                }
            }
        }
        Some(ch) if ch != '\n' => {
            sc.bump();
        }
        _ => {}
    }
}

fn try_char_literal(sc: &mut Scanner) -> Option<(usize, usize)> {
    let save_pos = sc.pos;
    let save_char = sc.char_pos;
    if prev_char(sc.text, sc.pos).is_some_and(|c| c.is_alphanumeric() || c == '_') {
        sc.bump();
        return None;
    }
    let start = sc.char_pos;
    sc.bump();
    if sc.peek() == Some('\\') {
        consume_escape(sc);
    } else if sc.peek().is_some_and(|c| c != '\'' && c != '\n') {
        sc.bump();
    }
    if sc.peek() == Some('\'') {
        sc.bump();
        return Some((start, sc.char_pos));
    }
    sc.pos = save_pos;
    sc.char_pos = save_char;
    sc.bump();
    None
}

fn try_rust_raw_string(sc: &mut Scanner) -> Option<(usize, usize)> {
    let rest = &sc.text[sc.pos..];
    let prefix_len = if rest.starts_with("br") || rest.starts_with("cr") {
        2
    } else if rest.starts_with('r') {
        1
    } else {
        return None;
    };
    let bytes = rest.as_bytes();
    let mut idx = prefix_len;
    while idx < bytes.len() && bytes[idx] == b'#' {
        idx += 1;
    }
    if idx >= bytes.len() || bytes[idx] != b'"' {
        return None;
    }
    let hashes = idx - prefix_len;
    let start = sc.char_pos;
    let mut i = idx + 1;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            let mut j = i + 1;
            let mut count = 0;
            while count < hashes && j < bytes.len() && bytes[j] == b'#' {
                j += 1;
                count += 1;
            }
            if count == hashes {
                sc.skip_bytes(j);
                return Some((start, sc.char_pos));
            }
        }
        i += 1;
    }
    sc.skip_bytes(bytes.len());
    Some((start, sc.char_pos))
}

fn try_rust_quote(sc: &mut Scanner) -> Option<(usize, usize, TokenKind)> {
    let save_pos = sc.pos;
    let save_char = sc.char_pos;
    let start = sc.char_pos;
    sc.bump();
    // Символьный литерал Rust содержит ровно один символ или escape.
    if sc.peek() == Some('\\') {
        consume_escape(sc);
    } else if sc.peek().is_some_and(|c| c != '\'' && c != '\n') {
        sc.bump();
    }
    if sc.peek() == Some('\'') {
        sc.bump();
        return Some((start, sc.char_pos, TokenKind::String));
    }
    // Иначе это время жизни: 'a, 'static.
    sc.pos = save_pos;
    sc.char_pos = save_char;
    sc.bump();
    if sc.peek().is_some_and(is_ident_start) {
        while sc.peek().is_some_and(|c| is_ident_continue(c, false)) {
            sc.bump();
        }
        return Some((start, sc.char_pos, TokenKind::Type));
    }
    sc.pos = save_pos;
    sc.char_pos = save_char;
    sc.bump();
    None
}

fn try_css_property(sc: &mut Scanner, text: &str) -> Option<(usize, usize)> {
    let prev_ok = text[..sc.pos]
        .chars()
        .rev()
        .find(|c| !c.is_whitespace())
        .is_none_or(|c| c == '{' || c == ';');
    if !prev_ok {
        return None;
    }
    let save_pos = sc.pos;
    let save_char = sc.char_pos;
    let start = sc.char_pos;
    while sc
        .peek()
        .is_some_and(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        sc.bump();
    }
    let mut probe = Scanner::new(&text[sc.pos..]);
    while probe.peek().is_some_and(|c| c == ' ' || c == '\t') {
        probe.bump();
    }
    if probe.peek() == Some(':') {
        Some((start, sc.char_pos))
    } else {
        sc.pos = save_pos;
        sc.char_pos = save_char;
        None
    }
}

/// Ключи/заголовки разделов в начале строки. Возвращает `true`, если токен добавлен.
fn try_line_key(sc: &mut Scanner, spec: &Spec, tokens: &mut Vec<Token>) -> bool {
    if !line_prefix_ok(
        sc.line_prefix(),
        spec.keys_allow_indent,
        spec.key_style == KeyStyle::Yaml,
    ) {
        return false;
    }
    match spec.key_style {
        KeyStyle::Yaml => {
            if (sc.starts_with("---") || sc.starts_with("..."))
                && sc.text[sc.pos + 3..]
                    .chars()
                    .next()
                    .is_none_or(|c| c.is_whitespace() || c == '#')
            {
                let start = sc.char_pos;
                sc.skip_bytes(3);
                push_token(tokens, TokenKind::Keyword, start, sc.char_pos);
                return true;
            }
            if sc.starts_with("- ") {
                let start = sc.char_pos;
                sc.skip_bytes(1);
                push_token(tokens, TokenKind::Keyword, start, sc.char_pos);
                return true;
            }
        }
        KeyStyle::Ini if sc.starts_with("[") => {
            let start = sc.char_pos;
            let rest = &sc.text[sc.pos..];
            if let Some(rel) = rest.find(']') {
                let end = rel + 1;
                sc.skip_bytes(end);
                push_token(tokens, TokenKind::Heading, start, sc.char_pos);
                return true;
            }
        }
        KeyStyle::Toml if sc.starts_with("[") => {
            let start = sc.char_pos;
            let rest = &sc.text[sc.pos..];
            let close = if rest.starts_with("[[") { "]]" } else { "]" };
            if let Some(rel) = rest.find(close) {
                let end = rel + close.len();
                sc.skip_bytes(end);
                push_token(tokens, TokenKind::Heading, start, sc.char_pos);
                return true;
            }
        }
        _ => {}
    }

    if spec.key_style == KeyStyle::Json {
        return false;
    }

    let line_end = sc.text[sc.pos..]
        .find('\n')
        .map_or(sc.text.len(), |rel| sc.pos + rel);
    let segment = &sc.text[sc.pos..line_end];

    let sep = match spec.key_style {
        KeyStyle::Ini => segment.find(['=', ':']),
        KeyStyle::Toml => find_unquoted(segment, '='),
        KeyStyle::Yaml => find_yaml_colon(segment),
        _ => None,
    };
    let Some(sep_index) = sep else { return false };
    if spec.key_style == KeyStyle::Yaml {
        let after = segment[sep_index + 1..].chars().next();
        if after.is_some_and(|c| !c.is_whitespace() && c != '#') {
            return false;
        }
    }
    let key = segment[..sep_index].trim_end();
    if key.is_empty() {
        return false;
    }
    let start = sc.char_pos;
    sc.skip_bytes(key.len());
    push_token(tokens, TokenKind::Property, start, sc.char_pos);
    true
}

fn find_unquoted(segment: &str, needle: char) -> Option<usize> {
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for (index, ch) in segment.char_indices() {
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' && q == '"' {
                escaped = true;
            } else if ch == q {
                quote = None;
            }
            continue;
        }
        if ch == '"' || ch == '\'' {
            quote = Some(ch);
        } else if ch == needle {
            return Some(index);
        } else if ch == '#' {
            return None;
        }
    }
    None
}

fn find_yaml_colon(segment: &str) -> Option<usize> {
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for (index, ch) in segment.char_indices() {
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' && q == '"' {
                escaped = true;
            } else if ch == q {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '#' if index == 0
                || segment[..index]
                    .chars()
                    .next_back()
                    .is_some_and(char::is_whitespace) =>
            {
                return None;
            }
            ':' => return Some(index),
            _ => {}
        }
    }
    None
}

// ============================================================================
// Наборы ключевых слов
// ============================================================================

const RUST_KEYWORDS: &[&str] = &[
    "as",
    "async",
    "await",
    "break",
    "const",
    "continue",
    "crate",
    "dyn",
    "else",
    "enum",
    "extern",
    "fn",
    "for",
    "if",
    "impl",
    "in",
    "let",
    "loop",
    "match",
    "mod",
    "move",
    "mut",
    "pub",
    "ref",
    "return",
    "self",
    "Self",
    "static",
    "struct",
    "super",
    "trait",
    "type",
    "unsafe",
    "use",
    "where",
    "while",
    "yield",
    "macro_rules",
    "union",
];
const RUST_TYPES: &[&str] = &[
    "bool", "char", "str", "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64",
    "u128", "usize", "f32", "f64", "String", "Vec", "Option", "Result", "Box", "Rc", "Arc",
    "HashMap", "HashSet", "BTreeMap", "BTreeSet",
];

const C_KEYWORDS: &[&str] = &[
    "auto",
    "break",
    "case",
    "const",
    "continue",
    "default",
    "do",
    "else",
    "enum",
    "extern",
    "for",
    "goto",
    "if",
    "inline",
    "register",
    "restrict",
    "return",
    "sizeof",
    "static",
    "struct",
    "switch",
    "typedef",
    "union",
    "volatile",
    "while",
    "_Alignas",
    "_Alignof",
    "_Atomic",
    "_Generic",
    "_Noreturn",
    "_Static_assert",
    "_Thread_local",
];
const C_TYPES: &[&str] = &[
    "void",
    "char",
    "short",
    "int",
    "long",
    "float",
    "double",
    "signed",
    "unsigned",
    "_Bool",
    "_Complex",
    "size_t",
    "ssize_t",
    "ptrdiff_t",
    "int8_t",
    "int16_t",
    "int32_t",
    "int64_t",
    "uint8_t",
    "uint16_t",
    "uint32_t",
    "uint64_t",
    "intptr_t",
    "uintptr_t",
    "bool",
    "FILE",
];
const CPP_KEYWORDS: &[&str] = &[
    "auto",
    "break",
    "case",
    "const",
    "continue",
    "default",
    "do",
    "else",
    "enum",
    "extern",
    "for",
    "goto",
    "if",
    "inline",
    "register",
    "restrict",
    "return",
    "sizeof",
    "static",
    "struct",
    "switch",
    "typedef",
    "union",
    "volatile",
    "while",
    "alignas",
    "alignof",
    "and",
    "and_eq",
    "asm",
    "bitand",
    "bitor",
    "catch",
    "class",
    "compl",
    "concept",
    "consteval",
    "constexpr",
    "constinit",
    "const_cast",
    "co_await",
    "co_return",
    "co_yield",
    "decltype",
    "delete",
    "dynamic_cast",
    "explicit",
    "export",
    "friend",
    "mutable",
    "namespace",
    "new",
    "noexcept",
    "not",
    "not_eq",
    "operator",
    "or",
    "or_eq",
    "private",
    "protected",
    "public",
    "reinterpret_cast",
    "requires",
    "static_assert",
    "static_cast",
    "template",
    "this",
    "thread_local",
    "throw",
    "try",
    "typeid",
    "typename",
    "using",
    "virtual",
    "xor",
    "xor_eq",
    "override",
    "final",
];
const CPP_TYPES: &[&str] = &[
    "bool",
    "char",
    "char8_t",
    "char16_t",
    "char32_t",
    "double",
    "float",
    "int",
    "long",
    "short",
    "signed",
    "unsigned",
    "void",
    "wchar_t",
    "size_t",
    "string",
    "vector",
    "map",
    "set",
    "unique_ptr",
    "shared_ptr",
];

const PYTHON_KEYWORDS: &[&str] = &[
    "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del", "elif",
    "else", "except", "finally", "for", "from", "global", "if", "import", "in", "is", "lambda",
    "nonlocal", "not", "or", "pass", "raise", "return", "try", "while", "with", "yield", "match",
    "case", "type",
];
const PYTHON_TYPES: &[&str] = &[
    "int",
    "float",
    "str",
    "bool",
    "list",
    "dict",
    "set",
    "tuple",
    "bytes",
    "bytearray",
    "object",
    "complex",
    "frozenset",
    "memoryview",
    "slice",
    "type",
];

const JS_KEYWORDS: &[&str] = &[
    "async",
    "await",
    "break",
    "case",
    "catch",
    "class",
    "const",
    "continue",
    "debugger",
    "default",
    "delete",
    "do",
    "else",
    "export",
    "extends",
    "finally",
    "for",
    "from",
    "function",
    "get",
    "if",
    "import",
    "in",
    "instanceof",
    "let",
    "new",
    "of",
    "return",
    "set",
    "static",
    "super",
    "switch",
    "this",
    "throw",
    "try",
    "typeof",
    "var",
    "void",
    "while",
    "with",
    "yield",
];
const JS_TYPES: &[&str] = &[
    "Array", "Object", "String", "Number", "Boolean", "Promise", "Map", "Set", "Date", "RegExp",
    "Error", "JSON", "Math", "Symbol", "BigInt",
];
const TS_KEYWORDS: &[&str] = &[
    "abstract",
    "any",
    "as",
    "asserts",
    "async",
    "await",
    "bigint",
    "boolean",
    "break",
    "case",
    "catch",
    "class",
    "const",
    "continue",
    "debugger",
    "declare",
    "default",
    "delete",
    "do",
    "else",
    "enum",
    "export",
    "extends",
    "finally",
    "for",
    "from",
    "function",
    "get",
    "if",
    "implements",
    "import",
    "in",
    "infer",
    "instanceof",
    "interface",
    "is",
    "keyof",
    "let",
    "module",
    "namespace",
    "never",
    "new",
    "number",
    "object",
    "of",
    "private",
    "protected",
    "public",
    "readonly",
    "return",
    "satisfies",
    "set",
    "static",
    "string",
    "super",
    "switch",
    "symbol",
    "this",
    "throw",
    "try",
    "type",
    "typeof",
    "undefined",
    "unique",
    "unknown",
    "var",
    "void",
    "while",
    "with",
    "yield",
];
const TS_TYPES: &[&str] = &[
    "Array", "Object", "String", "Number", "Boolean", "Promise", "Map", "Set", "Date", "RegExp",
    "Error", "JSON", "Math", "Record", "Partial", "Readonly", "Pick", "Omit",
];

const SQL_KEYWORDS: &[&str] = &[
    "select",
    "from",
    "where",
    "insert",
    "into",
    "values",
    "update",
    "set",
    "delete",
    "create",
    "table",
    "alter",
    "drop",
    "index",
    "view",
    "trigger",
    "procedure",
    "function",
    "primary",
    "key",
    "foreign",
    "references",
    "constraint",
    "unique",
    "not",
    "and",
    "or",
    "in",
    "is",
    "like",
    "between",
    "exists",
    "case",
    "when",
    "then",
    "else",
    "end",
    "as",
    "on",
    "join",
    "inner",
    "left",
    "right",
    "full",
    "outer",
    "cross",
    "group",
    "by",
    "order",
    "having",
    "limit",
    "offset",
    "union",
    "all",
    "distinct",
    "top",
    "asc",
    "desc",
    "begin",
    "commit",
    "rollback",
    "transaction",
    "if",
    "declare",
    "cursor",
    "for",
    "while",
    "loop",
    "return",
    "returns",
    "replace",
    "default",
    "check",
    "auto_increment",
    "database",
    "schema",
    "grant",
    "revoke",
    "use",
    "show",
    "describe",
    "explain",
    "with",
    "recursive",
    "over",
    "partition",
    "window",
    "rows",
    "range",
    "unbounded",
    "preceding",
    "following",
    "current",
    "row",
    "cast",
    "convert",
    "coalesce",
    "nullif",
];
const SQL_TYPES: &[&str] = &[
    "int",
    "integer",
    "bigint",
    "smallint",
    "tinyint",
    "decimal",
    "numeric",
    "float",
    "real",
    "double",
    "char",
    "varchar",
    "text",
    "blob",
    "date",
    "time",
    "timestamp",
    "datetime",
    "boolean",
    "bool",
    "json",
    "uuid",
    "serial",
    "bigserial",
    "bytea",
    "varchar2",
    "number",
    "clob",
];

const SHELL_KEYWORDS: &[&str] = &[
    "if", "then", "else", "elif", "fi", "for", "while", "until", "do", "done", "case", "esac",
    "in", "function", "select", "time", "coproc", "break", "continue", "return", "exit", "shift",
    "local", "export", "readonly", "declare", "typeset", "unset", "source", "alias", "unalias",
    "cd", "pwd", "echo", "printf", "read", "test", "trap", "set", "eval", "exec", "let", "true",
    "false",
];

const JAVA_KEYWORDS: &[&str] = &[
    "abstract",
    "assert",
    "break",
    "case",
    "catch",
    "class",
    "const",
    "continue",
    "default",
    "do",
    "else",
    "enum",
    "extends",
    "final",
    "finally",
    "for",
    "goto",
    "if",
    "implements",
    "import",
    "instanceof",
    "interface",
    "native",
    "new",
    "package",
    "private",
    "protected",
    "public",
    "return",
    "static",
    "strictfp",
    "super",
    "switch",
    "synchronized",
    "this",
    "throw",
    "throws",
    "transient",
    "try",
    "volatile",
    "while",
    "var",
    "record",
    "sealed",
    "permits",
    "yield",
];
const JAVA_TYPES: &[&str] = &[
    "boolean", "byte", "char", "double", "float", "int", "long", "short", "void", "String",
    "Object", "Integer", "Long", "Double", "Boolean", "List", "Map", "Set",
];

const GO_KEYWORDS: &[&str] = &[
    "break",
    "case",
    "chan",
    "const",
    "continue",
    "default",
    "defer",
    "else",
    "fallthrough",
    "for",
    "func",
    "go",
    "goto",
    "if",
    "import",
    "interface",
    "map",
    "package",
    "range",
    "return",
    "select",
    "struct",
    "switch",
    "type",
    "var",
];
const GO_TYPES: &[&str] = &[
    "bool",
    "byte",
    "complex64",
    "complex128",
    "error",
    "float32",
    "float64",
    "int",
    "int8",
    "int16",
    "int32",
    "int64",
    "rune",
    "string",
    "uint",
    "uint8",
    "uint16",
    "uint32",
    "uint64",
    "uintptr",
    "any",
    "comparable",
];

const PHP_KEYWORDS: &[&str] = &[
    "abstract",
    "and",
    "array",
    "as",
    "break",
    "callable",
    "case",
    "catch",
    "class",
    "clone",
    "const",
    "continue",
    "declare",
    "default",
    "do",
    "echo",
    "else",
    "elseif",
    "empty",
    "enddeclare",
    "endfor",
    "endforeach",
    "endif",
    "endswitch",
    "endwhile",
    "enum",
    "eval",
    "exit",
    "extends",
    "final",
    "finally",
    "fn",
    "for",
    "foreach",
    "function",
    "global",
    "goto",
    "if",
    "implements",
    "include",
    "include_once",
    "instanceof",
    "insteadof",
    "interface",
    "isset",
    "list",
    "match",
    "namespace",
    "new",
    "or",
    "print",
    "private",
    "protected",
    "public",
    "readonly",
    "require",
    "require_once",
    "return",
    "static",
    "switch",
    "throw",
    "trait",
    "try",
    "unset",
    "use",
    "var",
    "while",
    "xor",
    "yield",
    "from",
];
const PHP_TYPES: &[&str] = &[
    "bool", "boolean", "int", "integer", "float", "double", "string", "array", "object", "mixed",
    "void", "never", "iterable", "callable", "resource",
];

const BATCH_KEYWORDS: &[&str] = &[
    "echo", "set", "setlocal", "endlocal", "if", "else", "for", "in", "do", "goto", "call", "exit",
    "pause", "cls", "cd", "pushd", "popd", "copy", "move", "del", "erase", "ren", "mkdir", "md",
    "rmdir", "rd", "dir", "type", "find", "findstr", "start", "title", "color", "time", "date",
    "shift", "assoc", "ftype", "path", "prompt", "verify", "vol", "label", "break", "choice",
];

const POWERSHELL_KEYWORDS: &[&str] = &[
    "begin",
    "break",
    "catch",
    "class",
    "continue",
    "data",
    "define",
    "do",
    "dynamicparam",
    "else",
    "elseif",
    "end",
    "enum",
    "exit",
    "filter",
    "finally",
    "for",
    "foreach",
    "from",
    "function",
    "hidden",
    "if",
    "in",
    "param",
    "process",
    "return",
    "static",
    "switch",
    "throw",
    "trap",
    "try",
    "until",
    "using",
    "var",
    "while",
    "workflow",
    "parallel",
    "sequence",
    "inlinescript",
];
const POWERSHELL_TYPES: &[&str] = &[
    "int",
    "string",
    "bool",
    "object",
    "array",
    "hashtable",
    "void",
    "long",
    "double",
];

const MAKE_KEYWORDS: &[&str] = &[
    "ifeq", "ifneq", "ifdef", "ifndef", "else", "endif", "include", "-include", "sinclude",
    "define", "endef", "override", "export", "unexport", "vpath", "undefine",
];

// ============================================================================
// Разметка HTML/XML
// ============================================================================

fn tokenize_markup(text: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut sc = Scanner::new(text);
    while let Some(ch) = sc.peek() {
        if sc.starts_with("<!--") {
            let start = sc.char_pos;
            sc.skip_bytes(4);
            while !sc.eof() && !sc.starts_with("-->") {
                sc.bump();
            }
            if sc.starts_with("-->") {
                sc.skip_bytes(3);
            }
            push_token(&mut tokens, TokenKind::Comment, start, sc.char_pos);
            continue;
        }
        if sc.starts_with("<![CDATA[") {
            let start = sc.char_pos;
            sc.skip_bytes(9);
            while !sc.eof() && !sc.starts_with("]]>") {
                sc.bump();
            }
            if sc.starts_with("]]>") {
                sc.skip_bytes(3);
            }
            push_token(&mut tokens, TokenKind::String, start, sc.char_pos);
            continue;
        }
        if sc.starts_with("<!") || sc.starts_with("<?") {
            let start = sc.char_pos;
            let close = if sc.starts_with("<?") { "?>" } else { ">" };
            sc.skip_bytes(2);
            while !sc.eof() && !sc.starts_with(close) {
                sc.bump();
            }
            if sc.starts_with(close) {
                sc.skip_bytes(close.len());
            }
            push_token(&mut tokens, TokenKind::Preprocessor, start, sc.char_pos);
            continue;
        }
        if ch == '<' {
            let save_pos = sc.pos;
            let save_char = sc.char_pos;
            sc.bump();
            if sc.peek() == Some('/') {
                sc.bump();
            }
            let tag_start = sc.peek();
            if tag_start.is_some_and(|c| c.is_alphabetic() || c == '_' || c == ':') {
                let start = sc.char_pos;
                while sc.peek().is_some_and(|c| {
                    c.is_alphanumeric() || c == '_' || c == '-' || c == ':' || c == '.'
                }) {
                    sc.bump();
                }
                push_token(&mut tokens, TokenKind::Tag, start, sc.char_pos);
                loop {
                    while sc.peek().is_some_and(char::is_whitespace) {
                        sc.bump();
                    }
                    match sc.peek() {
                        None => break,
                        Some('>') => {
                            sc.bump();
                            break;
                        }
                        Some('/' | '=') => {
                            sc.bump();
                        }
                        Some(quote @ ('"' | '\'')) => {
                            let start = sc.char_pos;
                            sc.bump();
                            while let Some(c) = sc.peek() {
                                sc.bump();
                                if c == quote {
                                    break;
                                }
                            }
                            push_token(&mut tokens, TokenKind::String, start, sc.char_pos);
                        }
                        Some(_) => {
                            let start = sc.char_pos;
                            while sc.peek().is_some_and(|c| {
                                !c.is_whitespace() && !matches!(c, '=' | '>' | '/' | '<')
                            }) {
                                sc.bump();
                            }
                            if sc.char_pos > start {
                                push_token(&mut tokens, TokenKind::Attribute, start, sc.char_pos);
                            } else {
                                sc.bump();
                            }
                        }
                    }
                }
                continue;
            }
            sc.pos = save_pos;
            sc.char_pos = save_char;
            sc.bump();
            continue;
        }
        if ch == '&' {
            let rest = &text[sc.pos..];
            if let Some(rel) = rest.find(';') {
                let entity = &rest[1..rel];
                if !entity.is_empty()
                    && entity.len() <= 12
                    && entity
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '#')
                {
                    let start = sc.char_pos;
                    sc.skip_bytes(rel + 1);
                    push_token(&mut tokens, TokenKind::Constant, start, sc.char_pos);
                    continue;
                }
            }
        }
        sc.bump();
    }
    tokens
}

// ============================================================================
// Markdown и reStructuredText
// ============================================================================

fn char_count(s: &str) -> usize {
    s.chars().count()
}

fn tokenize_markdown(text: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut base = 0usize;
    let mut fence: Option<char> = None;
    for line in text.split_inclusive('\n') {
        let content = line.strip_suffix('\n').unwrap_or(line);
        let content = content.strip_suffix('\r').unwrap_or(content);
        let line_chars = char_count(content);
        let trimmed = content.trim_start();
        let indent = char_count(&content[..content.len() - trimmed.len()]);
        let push = |tokens: &mut Vec<Token>, kind, start: usize, end: usize| {
            if end > start {
                tokens.push(Token {
                    start: base + start,
                    end: base + end,
                    kind,
                });
            }
        };
        if let Some(fch) = fence {
            let close = trimmed.trim_end();
            if !close.is_empty() && close.chars().all(|c| c == fch) && close.chars().count() >= 3 {
                push(&mut tokens, TokenKind::Comment, 0, line_chars);
                fence = None;
            } else {
                push(&mut tokens, TokenKind::String, 0, line_chars);
            }
        } else if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fence = trimmed.chars().next();
            push(&mut tokens, TokenKind::Comment, 0, line_chars);
        } else if indent <= 3 && trimmed.starts_with('#') {
            let hashes = trimmed.chars().take_while(|&c| c == '#').count();
            let after = &trimmed[hashes..];
            if (1..=6).contains(&hashes)
                && (after.is_empty() || after.starts_with(' ') || after.starts_with('\t'))
            {
                push(&mut tokens, TokenKind::Heading, 0, line_chars);
            } else {
                markdown_inline(content, base, &mut tokens);
            }
        } else if is_horizontal_rule(trimmed) {
            push(&mut tokens, TokenKind::Comment, 0, line_chars);
        } else {
            let list_marker = markdown_list_marker(trimmed);
            if let Some(marker_len) = list_marker {
                push(&mut tokens, TokenKind::Keyword, indent, indent + marker_len);
            }
            markdown_inline(content, base, &mut tokens);
        }
        base += char_count(line);
    }
    tokens
}

fn is_horizontal_rule(trimmed: &str) -> bool {
    let compact: String = trimmed.chars().filter(|&c| c != ' ' && c != '\t').collect();
    let mut chars = compact.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    compact.len() >= 3 && matches!(first, '-' | '*' | '_') && chars.all(|c| c == first)
}

fn markdown_list_marker(trimmed: &str) -> Option<usize> {
    let mut chars = trimmed.chars();
    let first = chars.next()?;
    if matches!(first, '-' | '*' | '+') && chars.next().is_some_and(|c| c == ' ' || c == '\t') {
        return Some(1);
    }
    let digits = trimmed.chars().take_while(char::is_ascii_digit).count();
    if digits > 0 {
        let after = trimmed[digits..].chars().next();
        if matches!(after, Some('.' | ')'))
            && trimmed[digits + 1..]
                .chars()
                .next()
                .is_some_and(|c| c == ' ' || c == '\t')
        {
            return Some(digits + 1);
        }
    }
    None
}

fn markdown_inline(content: &str, base: usize, tokens: &mut Vec<Token>) {
    let mut sc = Scanner::new(content);
    while !sc.eof() {
        if sc.peek() == Some('`') {
            let start = sc.char_pos;
            let ticks = content[sc.pos..].chars().take_while(|&c| c == '`').count();
            sc.skip_bytes(ticks);
            let mut closed = None;
            while !sc.eof() {
                if sc.peek() == Some('`') {
                    let run = content[sc.pos..].chars().take_while(|&c| c == '`').count();
                    if run == ticks {
                        let end = sc.char_pos + ticks;
                        sc.skip_bytes(ticks);
                        closed = Some(end);
                        break;
                    }
                    sc.skip_bytes(run);
                } else {
                    sc.bump();
                }
            }
            let end = closed.unwrap_or(sc.char_pos);
            push_token(tokens, TokenKind::String, base + start, base + end);
            continue;
        }
        if sc.starts_with("](") {
            sc.skip_bytes(2);
            let url_start = sc.char_pos;
            while sc.peek().is_some_and(|c| c != ')' && c != '\n') {
                sc.bump();
            }
            if sc.peek() == Some(')') {
                push_token(
                    tokens,
                    TokenKind::Property,
                    base + url_start,
                    base + sc.char_pos,
                );
                sc.bump();
            }
            continue;
        }
        if sc.starts_with("<http://") || sc.starts_with("<https://") || sc.starts_with("<mailto:") {
            let start = sc.char_pos;
            sc.bump();
            while sc.peek().is_some_and(|c| c != '>' && c != '\n') {
                sc.bump();
            }
            if sc.peek() == Some('>') {
                push_token(
                    tokens,
                    TokenKind::Property,
                    base + start,
                    base + sc.char_pos,
                );
                sc.bump();
            }
            continue;
        }
        sc.bump();
    }
}

fn tokenize_rst(text: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut base = 0usize;
    for line in text.split_inclusive('\n') {
        let content = line.strip_suffix('\n').unwrap_or(line);
        let content = content.strip_suffix('\r').unwrap_or(content);
        let trimmed = content.trim();
        let line_chars = char_count(content);
        if content.trim_start().starts_with(".. ") {
            if line_chars > 0 {
                tokens.push(Token {
                    start: base,
                    end: base + line_chars,
                    kind: TokenKind::Comment,
                });
            }
        } else if is_rst_adornment(trimmed) {
            if line_chars > 0 {
                tokens.push(Token {
                    start: base,
                    end: base + line_chars,
                    kind: TokenKind::Heading,
                });
            }
        } else {
            markdown_inline(content, base, &mut tokens);
        }
        base += char_count(line);
    }
    tokens
}

fn is_rst_adornment(trimmed: &str) -> bool {
    let mut chars = trimmed.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    trimmed.len() >= 3 && "=-~^\"'`#*+:_".contains(first) && chars.all(|c| c == first)
}

// ============================================================================
// GTK: теги и применение подсветки
// ============================================================================

struct Palette {
    keyword: &'static str,
    type_name: &'static str,
    constant: &'static str,
    string: &'static str,
    comment: &'static str,
    number: &'static str,
    function: &'static str,
    property: &'static str,
    attribute: &'static str,
    tag: &'static str,
    variable: &'static str,
    heading: &'static str,
    preprocessor: &'static str,
}

const LIGHT_PALETTE: Palette = Palette {
    keyword: "#0033b3",
    type_name: "#00627a",
    constant: "#871094",
    string: "#067d17",
    comment: "#8c8c8c",
    number: "#1750eb",
    function: "#00627a",
    property: "#871094",
    attribute: "#174eb6",
    tag: "#0033b3",
    variable: "#871094",
    heading: "#0033b3",
    preprocessor: "#9e880d",
};

const DARK_PALETTE: Palette = Palette {
    keyword: "#569cd6",
    type_name: "#4ec9b0",
    constant: "#c586c0",
    string: "#ce9178",
    comment: "#6a9955",
    number: "#b5cea8",
    function: "#dcdcaa",
    property: "#9cdcfe",
    attribute: "#9cdcfe",
    tag: "#569cd6",
    variable: "#9cdcfe",
    heading: "#569cd6",
    preprocessor: "#dcdcaa",
};

/// Определяет тёмную тему по цвету фона редактора (с запасным вариантом).
#[allow(deprecated)]
pub fn is_dark_theme(text_view: &gtk::TextView) -> bool {
    if let Some(color) = text_view.style_context().lookup_color("theme_base_color") {
        let luminance = 0.2126 * f64::from(color.red())
            + 0.7152 * f64::from(color.green())
            + 0.0722 * f64::from(color.blue());
        return luminance < 0.5;
    }
    gtk::Settings::default().is_some_and(|settings| settings.is_gtk_application_prefer_dark_theme())
}

fn color_for(kind: TokenKind, palette: &Palette) -> &'static str {
    match kind {
        TokenKind::Keyword => palette.keyword,
        TokenKind::Type => palette.type_name,
        TokenKind::Constant => palette.constant,
        TokenKind::String => palette.string,
        TokenKind::Comment => palette.comment,
        TokenKind::Number => palette.number,
        TokenKind::Function => palette.function,
        TokenKind::Property => palette.property,
        TokenKind::Attribute => palette.attribute,
        TokenKind::Tag => palette.tag,
        TokenKind::Variable => palette.variable,
        TokenKind::Heading => palette.heading,
        TokenKind::Preprocessor => palette.preprocessor,
    }
}

fn prepare_tags(buffer: &gtk::TextBuffer, dark: bool) {
    let palette = if dark { &DARK_PALETTE } else { &LIGHT_PALETTE };
    let table = buffer.tag_table();
    for kind in TokenKind::ALL {
        if table.lookup(kind.tag_name()).is_some() {
            continue;
        }
        let tag = gtk::TextTag::new(Some(kind.tag_name()));
        tag.set_foreground(Some(color_for(kind, palette)));
        match kind {
            TokenKind::Keyword | TokenKind::Heading => tag.set_weight(700),
            TokenKind::Comment => tag.set_style(pango::Style::Italic),
            _ => {}
        }
        table.add(&tag);
    }
}

/// Удаляет все теги подсветки синтаксиса из буфера.
pub fn clear(buffer: &gtk::TextBuffer) {
    let start = buffer.start_iter();
    let end = buffer.end_iter();
    let table = buffer.tag_table();
    for kind in TokenKind::ALL {
        if let Some(tag) = table.lookup(kind.tag_name()) {
            buffer.remove_tag(&tag, &start, &end);
        }
    }
}

/// Пересчитывает и применяет подсветку ко всему тексту буфера.
pub fn highlight(buffer: &gtk::TextBuffer, language: Language, dark: bool) {
    clear(buffer);
    if buffer.char_count() as usize > MAX_HIGHLIGHT_BYTES {
        return;
    }
    let start = buffer.start_iter();
    let end = buffer.end_iter();
    let text = buffer.text(&start, &end, true);
    if text.len() > MAX_HIGHLIGHT_BYTES {
        return;
    }
    prepare_tags(buffer, dark);
    let tokens = tokenize(language, &text);
    let table = buffer.tag_table();
    for token in tokens {
        let Some(tag) = table.lookup(token.kind.tag_name()) else {
            continue;
        };
        let start = buffer.iter_at_offset(token.start as i32);
        let end = buffer.iter_at_offset(token.end as i32);
        buffer.apply_tag(&tag, &start, &end);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    const ALL_LANGUAGES: &[Language] = &[
        Language::Rust,
        Language::C,
        Language::Cpp,
        Language::Python,
        Language::JavaScript,
        Language::TypeScript,
        Language::Json,
        Language::Toml,
        Language::Yaml,
        Language::Ini,
        Language::Shell,
        Language::Html,
        Language::Xml,
        Language::Css,
        Language::Sql,
        Language::Java,
        Language::Markdown,
        Language::Go,
        Language::Php,
        Language::Batch,
        Language::PowerShell,
        Language::Tex,
        Language::Rst,
        Language::Makefile,
    ];

    fn with_text(language: Language, text: &str) -> Vec<(TokenKind, String)> {
        let chars: Vec<char> = text.chars().collect();
        tokenize(language, text)
            .into_iter()
            .map(|token| (token.kind, chars[token.start..token.end].iter().collect()))
            .collect()
    }

    fn has(tokens: &[(TokenKind, String)], kind: TokenKind, text: &str) -> bool {
        tokens.iter().any(|(k, t)| *k == kind && t == text)
    }

    #[test]
    fn detects_languages_by_path() {
        let cases = [
            ("main.rs", Some(Language::Rust)),
            ("Cargo.toml", Some(Language::Toml)),
            ("config.yaml", Some(Language::Yaml)),
            ("config.yml", Some(Language::Yaml)),
            ("app.conf", Some(Language::Ini)),
            ("script.sh", Some(Language::Shell)),
            ("index.html", Some(Language::Html)),
            ("icon.svg", Some(Language::Xml)),
            ("style.css", Some(Language::Css)),
            ("query.sql", Some(Language::Sql)),
            ("Main.java", Some(Language::Java)),
            ("README.md", Some(Language::Markdown)),
            ("main.go", Some(Language::Go)),
            ("index.php", Some(Language::Php)),
            ("run.bat", Some(Language::Batch)),
            ("script.ps1", Some(Language::PowerShell)),
            ("Makefile", Some(Language::Makefile)),
            (".bashrc", Some(Language::Shell)),
            (".gitconfig", Some(Language::Ini)),
            ("notes.txt", None),
            ("image.png", None),
        ];
        for (name, expected) in cases {
            assert_eq!(Language::from_path(Path::new(name)), expected, "{name}");
        }
    }

    #[test]
    fn rust_tokens_with_cyrillic_use_char_offsets() {
        let text = "// привет\nfn main() { let x = \"строка\"; let n = 42; }";
        let tokens = with_text(Language::Rust, text);
        assert!(has(&tokens, TokenKind::Comment, "// привет"));
        assert!(has(&tokens, TokenKind::Keyword, "fn"));
        assert!(has(&tokens, TokenKind::Function, "main"));
        assert!(has(&tokens, TokenKind::Keyword, "let"));
        assert!(has(&tokens, TokenKind::String, "\"строка\""));
        assert!(has(&tokens, TokenKind::Number, "42"));
    }

    #[test]
    fn rust_lifetimes_and_raw_strings() {
        let text = "fn f<'a>(s: &'a str) -> &'static str { let r = r#\"a\"b\"#; let c = 'x'; }";
        let tokens = with_text(Language::Rust, text);
        assert!(has(&tokens, TokenKind::Type, "'a"));
        assert!(has(&tokens, TokenKind::Type, "'static"));
        assert!(has(&tokens, TokenKind::String, "r#\"a\"b\"#"));
        assert!(has(&tokens, TokenKind::String, "'x'"));
        assert!(!tokens
            .iter()
            .any(|(_, t)| t.len() > 20 && t.starts_with('\'')));
    }

    #[test]
    fn json_distinguishes_keys_and_values() {
        let text = r#"{"name": "value", "count": 3, "ok": true}"#;
        let tokens = with_text(Language::Json, text);
        assert!(has(&tokens, TokenKind::Property, "\"name\""));
        assert!(has(&tokens, TokenKind::String, "\"value\""));
        assert!(has(&tokens, TokenKind::Property, "\"count\""));
        assert!(has(&tokens, TokenKind::Number, "3"));
        assert!(has(&tokens, TokenKind::Constant, "true"));
    }

    #[test]
    fn ini_highlights_sections_keys_and_comments() {
        let text = "[Section]\nkey = value\n; comment\nname=test\nOther = true\n";
        let tokens = with_text(Language::Ini, text);
        assert!(has(&tokens, TokenKind::Heading, "[Section]"));
        assert!(has(&tokens, TokenKind::Property, "key"));
        assert!(has(&tokens, TokenKind::Property, "name"));
        assert!(has(&tokens, TokenKind::Comment, "; comment"));
        assert!(has(&tokens, TokenKind::Constant, "true"));
    }

    #[test]
    fn yaml_keys_and_plain_apostrophes() {
        let text = "name: don't do it\nitems:\n  - title: hello\nflag: true\n# note\n";
        let tokens = with_text(Language::Yaml, text);
        assert!(has(&tokens, TokenKind::Property, "name"));
        assert!(has(&tokens, TokenKind::Property, "items"));
        assert!(has(&tokens, TokenKind::Property, "title"));
        assert!(has(&tokens, TokenKind::Constant, "true"));
        assert!(has(&tokens, TokenKind::Comment, "# note"));
        assert!(!tokens
            .iter()
            .any(|(k, t)| *k == TokenKind::String && t.len() > 5));
    }

    #[test]
    fn html_highlights_tags_attributes_and_comments() {
        let text = r#"<div class="box">text &amp; <!-- hi --></div>"#;
        let tokens = with_text(Language::Html, text);
        assert!(has(&tokens, TokenKind::Tag, "div"));
        assert!(has(&tokens, TokenKind::Attribute, "class"));
        assert!(has(&tokens, TokenKind::String, "\"box\""));
        assert!(has(&tokens, TokenKind::Constant, "&amp;"));
        assert!(has(&tokens, TokenKind::Comment, "<!-- hi -->"));
    }

    #[test]
    fn shell_highlights_variables_and_comments() {
        let tokens = with_text(Language::Shell, "echo $HOME # note\n");
        assert!(has(&tokens, TokenKind::Keyword, "echo"));
        assert!(has(&tokens, TokenKind::Variable, "$HOME"));
        assert!(has(&tokens, TokenKind::Comment, "# note"));

        let tokens = with_text(Language::Shell, "echo \"$HOME\"\n");
        assert!(has(&tokens, TokenKind::String, "\"$HOME\""));
    }

    #[test]
    fn batch_highlights_percent_variables_and_rem_comments() {
        let tokens = with_text(Language::Batch, "REM hello\necho %USERNAME% 100% done\n");
        assert!(has(&tokens, TokenKind::Comment, "REM hello"));
        assert!(has(&tokens, TokenKind::Keyword, "echo"));
        assert!(has(&tokens, TokenKind::Variable, "%USERNAME%"));
        assert!(!tokens
            .iter()
            .any(|(k, t)| *k == TokenKind::Variable && t == "% done"));
    }

    #[test]
    fn css_highlights_properties_and_colors() {
        let tokens = with_text(
            Language::Css,
            "@media screen {\n  body {\n    color: #ff0000;\n    margin: 10px;\n  }\n}\n",
        );
        assert!(has(&tokens, TokenKind::Keyword, "@media"));
        assert!(has(&tokens, TokenKind::Property, "color"));
        assert!(has(&tokens, TokenKind::Number, "#ff0000"));
        assert!(has(&tokens, TokenKind::Property, "margin"));
        assert!(has(&tokens, TokenKind::Number, "10px"));
    }

    #[test]
    fn c_preprocessor_and_strings() {
        let tokens = with_text(
            Language::C,
            "#include <stdio.h>\nint main() { char c = 'x'; }\n",
        );
        assert!(has(&tokens, TokenKind::Preprocessor, "#include"));
        assert!(has(&tokens, TokenKind::String, "<stdio.h>"));
        assert!(has(&tokens, TokenKind::Type, "int"));
        assert!(has(&tokens, TokenKind::Function, "main"));
        assert!(has(&tokens, TokenKind::String, "'x'"));
    }

    #[test]
    fn markdown_headings_code_and_lists() {
        let text = "# Заголовок\n- item `code`\n[link](https://example.org)\n```\nfn x() {}\n```\n";
        let tokens = with_text(Language::Markdown, text);
        assert!(has(&tokens, TokenKind::Heading, "# Заголовок"));
        assert!(has(&tokens, TokenKind::Keyword, "-"));
        assert!(has(&tokens, TokenKind::String, "`code`"));
        assert!(has(&tokens, TokenKind::Property, "https://example.org"));
        assert!(has(&tokens, TokenKind::String, "fn x() {}"));
    }

    #[test]
    fn all_languages_produce_valid_sorted_tokens() {
        let sample = "fn main() {\n  let s = \"привет\"; // коммент\n  x = 0x1F + 3.14;\n}\n";
        for language in ALL_LANGUAGES {
            let total = char_count(sample);
            let tokens = tokenize(*language, sample);
            let mut previous_end = 0;
            for token in &tokens {
                assert!(
                    token.start < token.end && token.end <= total,
                    "{language:?}: {:?}",
                    token
                );
                assert!(
                    token.start >= previous_end,
                    "{language:?}: пересечение токенов {:?}",
                    token
                );
                previous_end = token.end;
            }
        }
    }
}
