//! Чтение и запись текстовых файлов без привязки к GUI.
//!
//! Внутри редактор всегда хранит текст в UTF-8 и с переводами строк `\n`.
//! Кодировка и стиль переводов строк, обнаруженные при открытии файла,
//! запоминаются и используются при сохранении.

use std::fmt;
use std::fs;
use std::io;
use std::path::Path;

use encoding_rs::{UTF_16BE, UTF_16LE, UTF_8, WINDOWS_1251};

/// Файлы больше этого размера не открываем, чтобы редактор не «съел» всю память.
pub const MAX_FILE_SIZE: u64 = 64 * 1024 * 1024;

const UTF8_BOM: &[u8] = &[0xEF, 0xBB, 0xBF];
const UTF16LE_BOM: &[u8] = &[0xFF, 0xFE];
const UTF16BE_BOM: &[u8] = &[0xFE, 0xFF];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextEncoding {
    Utf8,
    Utf8Bom,
    Utf16Le,
    Utf16Be,
    Windows1251,
}

impl TextEncoding {
    pub const ALL: [TextEncoding; 5] = [
        TextEncoding::Utf8,
        TextEncoding::Utf8Bom,
        TextEncoding::Utf16Le,
        TextEncoding::Utf16Be,
        TextEncoding::Windows1251,
    ];

    /// Идентификатор для stateful-действий GTK.
    pub fn id(self) -> &'static str {
        match self {
            TextEncoding::Utf8 => "utf8",
            TextEncoding::Utf8Bom => "utf8bom",
            TextEncoding::Utf16Le => "utf16le",
            TextEncoding::Utf16Be => "utf16be",
            TextEncoding::Windows1251 => "windows1251",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|encoding| encoding.id() == id)
    }

    pub fn label(self) -> &'static str {
        match self {
            TextEncoding::Utf8 => "UTF-8",
            TextEncoding::Utf8Bom => "UTF-8 BOM",
            TextEncoding::Utf16Le => "UTF-16 LE",
            TextEncoding::Utf16Be => "UTF-16 BE",
            TextEncoding::Windows1251 => "Windows-1251",
        }
    }

    /// Название для пункта меню «Кодировка».
    pub fn menu_label(self) -> &'static str {
        match self {
            TextEncoding::Utf8 => "UTF-8",
            TextEncoding::Utf8Bom => "UTF-8 с BOM",
            TextEncoding::Utf16Le => "UTF-16 LE",
            TextEncoding::Utf16Be => "UTF-16 BE",
            TextEncoding::Windows1251 => "Windows-1251",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NewlineStyle {
    Lf,
    CrLf,
    Cr,
}

impl NewlineStyle {
    /// Порядок используется в меню «Концы строк».
    pub const ALL: [NewlineStyle; 3] = [NewlineStyle::CrLf, NewlineStyle::Lf, NewlineStyle::Cr];

    pub fn id(self) -> &'static str {
        match self {
            NewlineStyle::Lf => "lf",
            NewlineStyle::CrLf => "crlf",
            NewlineStyle::Cr => "cr",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|style| style.id() == id)
    }

    pub fn label(self) -> &'static str {
        match self {
            NewlineStyle::Lf => "Unix (LF)",
            NewlineStyle::CrLf => "Windows (CRLF)",
            NewlineStyle::Cr => "Mac (CR)",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            NewlineStyle::Lf => "LF",
            NewlineStyle::CrLf => "CRLF",
            NewlineStyle::Cr => "CR",
        }
    }
}

#[derive(Debug)]
pub struct DecodedFile {
    pub text: String,
    pub encoding: TextEncoding,
    pub newline: NewlineStyle,
}

#[derive(Debug)]
pub enum LoadError {
    Io(io::Error),
    TooLarge(u64),
    Binary,
    InvalidEncoding,
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::Io(error) => write!(f, "{error}"),
            LoadError::TooLarge(size) => write!(
                f,
                "Файл слишком большой ({:.1} МБ). Максимальный размер — {} МБ.",
                *size as f64 / (1024.0 * 1024.0),
                MAX_FILE_SIZE / (1024 * 1024)
            ),
            LoadError::Binary => write!(
                f,
                "Файл выглядит как двоичный: его нельзя открыть в текстовом редакторе."
            ),
            LoadError::InvalidEncoding => {
                write!(f, "Не удалось определить кодировку текста в файле.")
            }
        }
    }
}

impl std::error::Error for LoadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            LoadError::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for LoadError {
    fn from(error: io::Error) -> Self {
        LoadError::Io(error)
    }
}

/// Читает файл с диска и декодирует его.
pub fn load_file(path: &Path) -> Result<DecodedFile, LoadError> {
    let metadata = fs::metadata(path)?;
    if metadata.is_dir() {
        return Err(LoadError::Io(io::Error::new(
            io::ErrorKind::InvalidInput,
            "это папка, а не файл",
        )));
    }
    if metadata.len() > MAX_FILE_SIZE {
        return Err(LoadError::TooLarge(metadata.len()));
    }
    let bytes = fs::read(path)?;
    decode_bytes(&bytes)
}

/// Декодирует содержимое файла: UTF-8 (с BOM и без), UTF-16 LE/BE с BOM,
/// иначе — Windows-1251 (типичная кодировка старых русскоязычных .txt).
pub fn decode_bytes(bytes: &[u8]) -> Result<DecodedFile, LoadError> {
    let (text, encoding) = if let Some(rest) = bytes.strip_prefix(UTF8_BOM) {
        let (text, had_errors) = UTF_8.decode_without_bom_handling(rest);
        if had_errors {
            return Err(LoadError::InvalidEncoding);
        }
        (text.into_owned(), TextEncoding::Utf8Bom)
    } else if let Some(rest) = bytes.strip_prefix(UTF16LE_BOM) {
        let (text, had_errors) = UTF_16LE.decode_without_bom_handling(rest);
        if had_errors {
            return Err(LoadError::InvalidEncoding);
        }
        (text.into_owned(), TextEncoding::Utf16Le)
    } else if let Some(rest) = bytes.strip_prefix(UTF16BE_BOM) {
        let (text, had_errors) = UTF_16BE.decode_without_bom_handling(rest);
        if had_errors {
            return Err(LoadError::InvalidEncoding);
        }
        (text.into_owned(), TextEncoding::Utf16Be)
    } else {
        if bytes.contains(&0) {
            return Err(LoadError::Binary);
        }
        match std::str::from_utf8(bytes) {
            Ok(text) => (text.to_owned(), TextEncoding::Utf8),
            Err(_) => {
                let (text, had_errors) = WINDOWS_1251.decode_without_bom_handling(bytes);
                if had_errors {
                    return Err(LoadError::InvalidEncoding);
                }
                (text.into_owned(), TextEncoding::Windows1251)
            }
        }
    };

    // UTF-16 без BOM (или «битый» UTF-16) может дать NUL внутри строки.
    if text.contains('\0') {
        return Err(LoadError::Binary);
    }

    let newline = detect_newline(&text);
    let text = normalize_newlines(&text);

    Ok(DecodedFile {
        text,
        encoding,
        newline,
    })
}

/// Определяет преобладающий стиль переводов строк.
/// При равенстве голосов побеждает CRLF, затем LF.
pub fn detect_newline(text: &str) -> NewlineStyle {
    let bytes = text.as_bytes();
    let (mut crlf, mut lf, mut cr) = (0usize, 0usize, 0usize);
    let mut index = 0usize;
    while index < bytes.len() {
        match bytes[index] {
            b'\r' => {
                if bytes.get(index + 1) == Some(&b'\n') {
                    crlf += 1;
                    index += 2;
                    continue;
                }
                cr += 1;
            }
            b'\n' => lf += 1,
            _ => {}
        }
        index += 1;
    }

    let max = crlf.max(lf).max(cr);
    if max == 0 || crlf == max {
        if max == 0 {
            NewlineStyle::Lf
        } else {
            NewlineStyle::CrLf
        }
    } else if lf == max {
        NewlineStyle::Lf
    } else {
        NewlineStyle::Cr
    }
}

/// Приводит все переводы строк к `\n` — внутреннему формату редактора.
pub fn normalize_newlines(text: &str) -> String {
    if !text.contains('\r') {
        return text.to_owned();
    }

    let mut result = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            result.push('\n');
        } else {
            result.push(ch);
        }
    }
    result
}

/// Преобразует внутренний текст (`\n`) в текст с выбранными переводами строк.
pub fn apply_newline_style(text: &str, style: NewlineStyle) -> String {
    let normalized = normalize_newlines(text);
    match style {
        NewlineStyle::Lf => normalized,
        NewlineStyle::CrLf => normalized.replace('\n', "\r\n"),
        NewlineStyle::Cr => normalized.replace('\n', "\r"),
    }
}

/// Кодирует текст для записи на диск, добавляя BOM, где это принято.
pub fn encode_text(text: &str, encoding: TextEncoding, newline: NewlineStyle) -> Vec<u8> {
    let text = apply_newline_style(text, newline);
    match encoding {
        TextEncoding::Utf8 => text.into_bytes(),
        TextEncoding::Utf8Bom => {
            let mut bytes = Vec::with_capacity(text.len() + UTF8_BOM.len());
            bytes.extend_from_slice(UTF8_BOM);
            bytes.extend_from_slice(text.as_bytes());
            bytes
        }
        TextEncoding::Utf16Le => encode_utf16(&text, true),
        TextEncoding::Utf16Be => encode_utf16(&text, false),
        TextEncoding::Windows1251 => {
            // encoding_rs заменяет непредставимые символы HTML-сущностями вида &#1234;.
            // Для блокнота это лучше, чем потеря данных, и не требует лишних диалогов.
            let (bytes, _, _) = WINDOWS_1251.encode(&text);
            bytes.into_owned()
        }
    }
}

fn encode_utf16(text: &str, little_endian: bool) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(2 + text.len() * 2);
    bytes.extend_from_slice(if little_endian {
        UTF16LE_BOM
    } else {
        UTF16BE_BOM
    });
    for unit in text.encode_utf16() {
        let pair = if little_endian {
            unit.to_le_bytes()
        } else {
            unit.to_be_bytes()
        };
        bytes.extend_from_slice(&pair);
    }
    bytes
}

/// Записывает текст в файл в выбранной кодировке и с выбранными переводами строк.
pub fn save_file(
    path: &Path,
    text: &str,
    encoding: TextEncoding,
    newline: NewlineStyle,
) -> io::Result<()> {
    let bytes = encode_text(text, encoding, newline);
    fs::write(path, bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_plain_utf8_and_detects_crlf() {
        let decoded = decode_bytes("Привет\r\nмир\r\n".as_bytes()).unwrap();
        assert_eq!(decoded.encoding, TextEncoding::Utf8);
        assert_eq!(decoded.newline, NewlineStyle::CrLf);
        assert_eq!(decoded.text, "Привет\nмир\n");
    }

    #[test]
    fn detects_dominant_newline_style() {
        assert_eq!(detect_newline("a\nb\nc\n"), NewlineStyle::Lf);
        assert_eq!(detect_newline("a\r\nb\r\n"), NewlineStyle::CrLf);
        assert_eq!(detect_newline("a\rb\r"), NewlineStyle::Cr);
        assert_eq!(detect_newline("a\r\nb\r\nc\n"), NewlineStyle::CrLf);
        assert_eq!(detect_newline("a\nb\r\nc\r\n"), NewlineStyle::CrLf);
        assert_eq!(detect_newline(""), NewlineStyle::Lf);
    }

    #[test]
    fn normalizes_mixed_newlines() {
        assert_eq!(normalize_newlines("a\r\nb\rc\nd"), "a\nb\nc\nd");
        assert_eq!(
            apply_newline_style("a\nb\n", NewlineStyle::CrLf),
            "a\r\nb\r\n"
        );
        assert_eq!(apply_newline_style("a\nb", NewlineStyle::Cr), "a\rb");
    }

    #[test]
    fn utf8_bom_roundtrip() {
        let original = "Первая строка\nВторая строка\n";
        let bytes = encode_text(original, TextEncoding::Utf8Bom, NewlineStyle::CrLf);
        assert!(bytes.starts_with(UTF8_BOM));
        let decoded = decode_bytes(&bytes).unwrap();
        assert_eq!(decoded.encoding, TextEncoding::Utf8Bom);
        assert_eq!(decoded.newline, NewlineStyle::CrLf);
        assert_eq!(decoded.text, original);
    }

    #[test]
    fn utf16_le_and_be_roundtrip() {
        let original = "Привет, мир! 😀\nSecond line\n";
        for (encoding, line) in [
            (TextEncoding::Utf16Le, NewlineStyle::CrLf),
            (TextEncoding::Utf16Be, NewlineStyle::Lf),
        ] {
            let bytes = encode_text(original, encoding, line);
            let decoded = decode_bytes(&bytes).unwrap();
            assert_eq!(decoded.encoding, encoding);
            assert_eq!(decoded.newline, line);
            assert_eq!(decoded.text, original);
        }
    }

    #[test]
    fn windows_1251_fallback_and_roundtrip() {
        // "Привет, мир!" в Windows-1251.
        let cp1251 = [
            0xCF, 0xF0, 0xE8, 0xE2, 0xE5, 0xF2, 0x2C, 0x20, 0xEC, 0xE8, 0xF0, 0x21,
        ];
        let decoded = decode_bytes(&cp1251).unwrap();
        assert_eq!(decoded.encoding, TextEncoding::Windows1251);
        assert_eq!(decoded.text, "Привет, мир!");
        assert_eq!(decoded.newline, NewlineStyle::Lf);

        let encoded = encode_text(&decoded.text, decoded.encoding, decoded.newline);
        assert_eq!(encoded, cp1251);
    }

    #[test]
    fn windows_1251_roundtrip_with_crlf() {
        let mut input = vec![0xCF, 0xF0, 0xE8, 0xE2, 0xE5, 0xF2];
        input.extend_from_slice(b"\r\n");
        input.extend_from_slice(&[0xEC, 0xE8, 0xF0]);
        let decoded = decode_bytes(&input).unwrap();
        assert_eq!(decoded.text, "Привет\nмир");
        assert_eq!(decoded.newline, NewlineStyle::CrLf);
        let encoded = encode_text(&decoded.text, decoded.encoding, decoded.newline);
        assert_eq!(encoded, input);
    }

    #[test]
    fn rejects_binary_data() {
        assert!(matches!(
            decode_bytes(b"PNG\0\x01\x02"),
            Err(LoadError::Binary)
        ));
    }

    #[test]
    fn empty_file_is_utf8_with_lf() {
        let decoded = decode_bytes(b"").unwrap();
        assert_eq!(decoded.encoding, TextEncoding::Utf8);
        assert_eq!(decoded.newline, NewlineStyle::Lf);
        assert!(decoded.text.is_empty());
    }

    #[test]
    fn file_roundtrip_on_disk() {
        let dir = std::env::temp_dir().join(format!("nfk-document-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("пример.txt");

        save_file(
            &path,
            "Строка 1\nСтрока 2\n",
            TextEncoding::Utf8Bom,
            NewlineStyle::CrLf,
        )
        .unwrap();
        let decoded = load_file(&path).unwrap();
        assert_eq!(decoded.text, "Строка 1\nСтрока 2\n");
        assert_eq!(decoded.encoding, TextEncoding::Utf8Bom);
        assert_eq!(decoded.newline, NewlineStyle::CrLf);

        let _ = fs::remove_dir_all(&dir);
    }
}
