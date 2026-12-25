use super::input::TextInput;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Column {
    Name,
    Value,
}

#[derive(Debug, Default)]
pub struct Pair {
    pub name: TextInput,
    pub value: TextInput,
}

impl Pair {
    fn is_empty(&self) -> bool {
        self.name.text().is_empty() && self.value.text().is_empty()
    }
}

/// Baris yang kedua selnya kosong atau hanya spasi tidak ikut disimpan dan dikirim.
pub fn is_blank(name: &str, value: &str) -> bool {
    name.trim().is_empty() && value.trim().is_empty()
}

/// Tabel nama dan nilai yang bisa diedit, untuk header dan query.
#[derive(Debug)]
pub struct PairEditor {
    // Selalu diakhiri tepat satu baris kosong, tempat menambah baris baru.
    rows: Vec<Pair>,
    row: usize,
    column: Column,
    // Baris teratas yang terlihat.
    scroll: usize,
}

impl PairEditor {
    pub fn new<'a>(pairs: impl Iterator<Item = (&'a str, &'a str)>) -> Self {
        let mut rows: Vec<Pair> = pairs
            .filter(|(name, value)| !is_blank(name, value))
            .map(|(name, value)| Pair {
                name: TextInput::new(name),
                value: TextInput::new(value),
            })
            .collect();
        rows.push(Pair::default());
        Self {
            rows,
            row: 0,
            column: Column::Name,
            scroll: 0,
        }
    }

    /// Isi baris yang tidak kosong, apa adanya.
    pub fn filled(&self) -> impl Iterator<Item = (&str, &str)> {
        self.rows
            .iter()
            .map(|pair| (pair.name.text(), pair.value.text()))
            .filter(|(name, value)| !is_blank(name, value))
    }

    /// Semua baris, termasuk baris kosong di akhir.
    pub fn rows_mut(&mut self) -> &mut [Pair] {
        &mut self.rows
    }

    /// Baris dan kolom sel yang sedang aktif.
    pub fn active(&self) -> (usize, Column) {
        (self.row, self.column)
    }

    /// Geser gulir seperlunya supaya baris aktif terlihat dalam `height` baris,
    /// lalu kembalikan baris teratas.
    pub fn scroll_to_active(&mut self, height: usize) -> usize {
        self.scroll = self
            .scroll
            .min(self.rows.len().saturating_sub(height))
            .max((self.row + 1).saturating_sub(height))
            .min(self.row);
        self.scroll
    }

    /// Ubah isi sel aktif.
    pub fn edit(&mut self, change: impl FnOnce(&mut TextInput)) {
        if let Some(cell) = self.cell() {
            change(cell);
            self.keep_one_empty_row();
        }
    }

    /// Dari nama ke nilai, lalu dari nilai ke nama di baris berikutnya.
    pub fn enter(&mut self) {
        match self.column {
            Column::Name => self.go_to(self.row, Column::Value),
            Column::Value => self.go_to(self.row + 1, Column::Name),
        }
    }

    /// Naik satu baris. `false` kalau sudah di baris pertama.
    pub fn up(&mut self) -> bool {
        let Some(row) = self.row.checked_sub(1) else {
            return false;
        };
        self.go_to(row, self.column);
        true
    }

    pub fn down(&mut self) {
        self.go_to(self.row + 1, self.column);
    }

    /// Geser kursor ke kiri. Di awal nilai, pindah ke akhir nama.
    pub fn left(&mut self) {
        let column = self.column;
        match self.cell() {
            Some(cell) if column == Column::Value && cell.at_start() => {
                self.go_to(self.row, Column::Name);
            }
            Some(cell) => cell.left(),
            None => {}
        }
    }

    /// Geser kursor ke kanan. Di akhir nama, pindah ke awal nilai.
    pub fn right(&mut self) {
        let column = self.column;
        match self.cell() {
            Some(cell) if column == Column::Name && cell.at_end() => {
                self.column = Column::Value;
                self.edit(TextInput::home);
            }
            Some(cell) => cell.right(),
            None => {}
        }
    }

    /// Hapus baris aktif. Baris kosong di akhir tidak bisa dihapus.
    pub fn delete_row(&mut self) {
        if self.row + 1 >= self.rows.len() {
            return;
        }
        self.rows.remove(self.row);
        self.keep_one_empty_row();
        self.go_to(self.row, self.column);
    }

    // Pindah ke sel lain dengan kursor di akhir teks. Baris di luar tabel diabaikan.
    fn go_to(&mut self, row: usize, column: Column) {
        if row < self.rows.len() {
            self.row = row;
            self.column = column;
            self.edit(TextInput::end);
        }
    }

    fn cell(&mut self) -> Option<&mut TextInput> {
        self.rows.get_mut(self.row).map(|pair| match self.column {
            Column::Name => &mut pair.name,
            Column::Value => &mut pair.value,
        })
    }

    fn keep_one_empty_row(&mut self) {
        let filled = self
            .rows
            .iter()
            .rposition(|pair| !pair.is_empty())
            .map_or(0, |last| last + 1);
        // Kalau baris aktif termasuk yang kosong di akhir, baris itu yang dipertahankan,
        // supaya kursor tidak meloncat saat isinya dihapus.
        let empty = if (filled..self.rows.len()).contains(&self.row) {
            self.rows.swap_remove(self.row)
        } else {
            Pair::default()
        };
        self.rows.truncate(filled);
        self.rows.push(empty);
        self.row = self.row.min(filled);
    }
}
