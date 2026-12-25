use ratatui::style::Style;
use ratatui::text::Span;
use std::ops::Range;

/// Posisi setiap baris layar di dalam sebuah teks, setelah dibungkus.
///
/// `Paragraph::wrap` membungkus ulang dari awal teks di setiap gambar ulang, jadi
/// makin lambat di bagian bawah response yang besar. Di sini cukup dihitung sekali.
#[derive(Debug)]
pub struct WrappedRows {
    width: usize,
    rows: Vec<Range<usize>>,
}

impl WrappedRows {
    pub fn new(text: &str, width: usize) -> Self {
        let mut rows = Vec::new();
        let mut start = 0;
        for line in text.split_inclusive('\n') {
            let content = line.trim_end_matches(['\n', '\r']);
            wrap_line(content, start, width.max(1), &mut rows);
            start += line.len();
        }
        Self { width, rows }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    /// Jarak gulir terjauh, yaitu saat baris terakhir ada di dasar panel.
    pub fn max_scroll(&self, height: usize) -> usize {
        self.rows.len().saturating_sub(height)
    }

    /// Baris yang terlihat, dan apakah baris itu awal dari sebuah baris teks.
    /// `text` harus teks yang sama dengan saat dibungkus.
    pub fn visible<'a>(
        &'a self,
        text: &'a str,
        scroll: usize,
        height: usize,
    ) -> impl Iterator<Item = (bool, &'a str)> {
        self.rows.iter().skip(scroll).take(height).map(|row| {
            let starts_line = text
                .get(..row.start)
                .is_some_and(|before| before.is_empty() || before.ends_with('\n'));
            (starts_line, text.get(row.clone()).unwrap_or_default())
        })
    }
}

fn wrap_line(line: &str, offset: usize, width: usize, rows: &mut Vec<Range<usize>>) {
    let mut row_start = 0;

    if line.bytes().all(|byte| matches!(byte, b' '..=b'~')) {
        // Jalur cepat: di ASCII biasa, satu byte selalu satu sel.
        while line.len() - row_start > width {
            rows.push(offset + row_start..offset + row_start + width);
            row_start += width;
        }
    } else {
        let mut used = 0;
        let mut position = 0;
        for symbol in Span::raw(line)
            .styled_graphemes(Style::new())
            .map(|grapheme| grapheme.symbol)
        {
            // Ratatui melewati karakter kontrol, jadi posisinya tidak selalu berurutan.
            position += line
                .get(position..)
                .and_then(|rest| rest.find(symbol))
                .unwrap_or(0);
            let symbol_width = Span::raw(symbol).width();
            if used + symbol_width > width && position > row_start {
                rows.push(offset + row_start..offset + position);
                row_start = position;
                used = 0;
            }
            used += symbol_width;
            position += symbol.len();
        }
    }

    rows.push(offset + row_start..offset + line.len());
}
