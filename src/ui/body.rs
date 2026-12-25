use crate::core::json::json_error_line;
use ratatui::layout::{Position, Rect};
use ratatui::style::Style;
use ratatui_textarea::{CursorMove, TextArea, WrapMode};

/// Editor body multi-baris.
#[derive(Debug)]
pub struct BodyEditor {
    area: TextArea<'static>,
    // Dipertahankan, supaya body yang dibuka lalu disimpan tidak berubah diam-diam.
    line_ending: &'static str,
    // Hasil pengecekan JSON terakhir. `None` berarti isinya berubah sejak itu.
    json_check: Option<JsonCheck>,
}

#[derive(Debug, Clone, Copy)]
struct JsonCheck {
    error_line: Option<usize>,
}

impl BodyEditor {
    pub fn new(text: &str) -> Self {
        let line_ending = line_ending(text);
        let mut area = TextArea::new(text.split(line_ending).map(str::to_string).collect());
        area.set_wrap_mode(WrapMode::Glyph);
        area.set_max_histories(0);
        // Kursornya memakai kursor terminal, sama seperti isian lain.
        area.set_cursor_style(Style::new());
        area.set_cursor_line_style(Style::new());
        Self {
            area,
            line_ending,
            json_check: None,
        }
    }

    pub fn text(&self) -> String {
        self.area.lines().join(self.line_ending)
    }

    /// Sama dengan `text() == other`, tanpa menyalin isinya.
    pub fn is_same_as(&self, other: &str) -> bool {
        other.split(self.line_ending).eq(self.area.lines())
    }

    pub fn is_empty(&self) -> bool {
        self.area.is_empty()
    }

    /// Ubah isi editor.
    pub fn edit(&mut self, change: impl FnOnce(&mut TextArea)) {
        change(&mut self.area);
        self.json_check = None;
    }

    pub fn move_cursor(&mut self, movement: CursorMove) {
        self.area.move_cursor(movement);
    }

    /// Sisipkan teks tempelan beserta barisnya. Karakter kontrol lain dibuang.
    pub fn paste(&mut self, pasted: &str) {
        // Banyak terminal mengirim baris baru di teks tempelan sebagai `\r`.
        let mut clean = pasted.replace("\r\n", "\n").replace('\r', "\n");
        clean.retain(|c| !c.is_control() || matches!(c, '\n' | '\t'));
        self.edit(|area| {
            area.insert_str(clean);
        });
    }

    /// Nomor baris kesalahan JSON pertama. Body kosong bukan kesalahan.
    pub fn json_error_line(&mut self) -> Option<usize> {
        if self.is_empty() {
            return None;
        }
        let check = self.json_check.unwrap_or_else(|| JsonCheck {
            error_line: json_error_line(&self.text()),
        });
        self.json_check = Some(check);
        check.error_line
    }

    pub fn widget(&self) -> &TextArea<'static> {
        &self.area
    }

    /// Posisi kursor di layar, setelah editor digambar di `area`.
    pub fn cursor_position(&self, area: Rect) -> Position {
        let cursor = self.area.screen_cursor();
        let (top, left) = self.area.scroll_offset();
        let offset = |position: usize, scroll: u16, size: u16| {
            let offset = position.saturating_sub(usize::from(scroll));
            // Di akhir baris yang penuh, kursor menempel di sel terakhirnya.
            u16::try_from(offset)
                .unwrap_or(u16::MAX)
                .min(size.saturating_sub(1))
        };
        Position::new(
            area.x + offset(cursor.col, left, area.width),
            area.y + offset(cursor.row, top, area.height),
        )
    }
}

/// `\r\n` hanya kalau semua barisnya begitu. Di teks campuran, `\r` tetap jadi isi baris.
fn line_ending(text: &str) -> &'static str {
    let windows = text.matches("\r\n").count();
    if windows > 0 && windows == text.matches('\n').count() {
        "\r\n"
    } else {
        "\n"
    }
}
