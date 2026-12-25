use ratatui::text::Span;

/// Isian teks satu baris dengan kursor.
#[derive(Debug, Default)]
pub struct TextInput {
    text: String,
    // Posisi byte, selalu di batas karakter.
    cursor: usize,
    // Awal bagian yang terlihat saat teks lebih panjang dari ruangnya.
    scroll: usize,
}

impl TextInput {
    /// Isi awal, dengan kursor di akhir teks.
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_string(),
            cursor: text.len(),
            scroll: 0,
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn at_start(&self) -> bool {
        self.cursor == 0
    }

    pub fn at_end(&self) -> bool {
        self.cursor == self.text.len()
    }

    pub fn insert(&mut self, character: char) {
        self.text.insert(self.cursor, character);
        self.cursor += character.len_utf8();
    }

    /// Sisipkan teks tempelan. Baris baru dan karakter kontrol lain dibuang.
    pub fn paste(&mut self, pasted: &str) {
        let clean: String = pasted.chars().filter(|c| !c.is_control()).collect();
        self.text.insert_str(self.cursor, &clean);
        self.cursor += clean.len();
    }

    pub fn backspace(&mut self) {
        if self.cursor > 0 {
            self.left();
            self.text.remove(self.cursor);
        }
    }

    pub fn delete(&mut self) {
        if self.cursor < self.text.len() {
            self.text.remove(self.cursor);
        }
    }

    pub fn left(&mut self) {
        self.cursor -= self
            .before_cursor()
            .chars()
            .next_back()
            .map_or(0, char::len_utf8);
    }

    pub fn right(&mut self) {
        self.cursor += self
            .text
            .get(self.cursor..)
            .and_then(|rest| rest.chars().next())
            .map_or(0, char::len_utf8);
    }

    pub fn home(&mut self) {
        self.cursor = 0;
    }

    pub fn end(&mut self) {
        self.cursor = self.text.len();
    }

    /// Bagian teks yang dimulai dari posisi gulir, dan kolom kursor di dalamnya.
    /// Gulir digeser seperlunya supaya kursor selalu terlihat dalam `width` sel.
    pub fn view(&mut self, width: usize) -> (&str, usize) {
        // Satu sel disisakan untuk kursor yang berada tepat setelah teks.
        let room = width.saturating_sub(1);
        let furthest = start_of_last(&self.text, room);
        let nearest = start_of_last(self.before_cursor(), room);
        self.scroll = self.scroll.min(furthest).min(self.cursor).max(nearest);

        let visible = self.text.get(self.scroll..).unwrap_or_default();
        let before = self.text.get(self.scroll..self.cursor).unwrap_or_default();
        (visible, Span::raw(before).width())
    }

    fn before_cursor(&self) -> &str {
        self.text.get(..self.cursor).unwrap_or_default()
    }
}

/// Awal dari potongan akhir `text` yang masih muat dalam `width` sel.
fn start_of_last(text: &str, width: usize) -> usize {
    let mut used = 0;
    let mut start = text.len();
    for (index, character) in text.char_indices().rev() {
        used += Span::raw(character.encode_utf8(&mut [0; 4]) as &str).width();
        if used > width {
            break;
        }
        start = index;
    }
    start
}
