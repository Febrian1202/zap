//! Semua gambar layar kerja. Satu fungsi kecil untuk tiap bagian.

use super::app::{
    App, AppMode, AppStatus, Focus, NamePurpose, RequestTab, ResponseTab, ScreenSize,
};
use super::auth::{AuthEditor, AuthKind};
use super::body::BodyEditor;
use super::input::TextInput;
use super::pairs::{Column, PairEditor};
use super::wrap::WrappedRows;
use crate::core::request::HttpMethod;
use crate::core::storage::SavedRequest;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, List, ListItem, ListState, Padding, Paragraph, Wrap},
};

// Warna bar ditetapkan di kedua sisi, supaya terbaca di terminal terang dan gelap.
const BAR_BG: Color = Color::Indexed(236);
const BAR_FG: Color = Color::Indexed(255);
const BAR_DIM: Color = Color::Indexed(246);
const DIM: Color = Color::DarkGray;

pub fn draw(f: &mut Frame, app: &mut App) {
    app.screen = ScreenSize::of(f.area().width, f.area().height);
    if app.screen == ScreenSize::TooSmall {
        draw_too_small(f, app);
        return;
    }

    let [url_area, body_area, status_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .areas(f.area());

    draw_url_bar(f, app, url_area);
    if app.screen == ScreenSize::Compact {
        match app.compact_panel() {
            Focus::Collection => draw_collection(f, app, body_area),
            Focus::Response => draw_response(f, app, body_area),
            _ => draw_request(f, app, body_area),
        }
    } else {
        let sidebar_width = (body_area.width / 4).clamp(24, 30);
        let [collection_area, main_area] =
            Layout::horizontal([Constraint::Length(sidebar_width), Constraint::Fill(1)])
                .areas(body_area);
        let [request_area, response_area] =
            Layout::vertical([Constraint::Percentage(45), Constraint::Fill(1)]).areas(main_area);

        draw_collection(f, app, collection_area);
        draw_request(f, app, request_area);
        draw_response(f, app, response_area);
    }
    draw_status_bar(f, app, status_area);

    match &mut app.mode {
        AppMode::Normal => {}
        AppMode::EnvPopUp => draw_env_popup(f, app),
        AppMode::MethodPopUp => draw_method_popup(f, app),
        AppMode::NamePopUp {
            input,
            error,
            purpose,
        } => {
            let title = match purpose {
                NamePurpose::Save { .. } => "Simpan Request",
                NamePurpose::Rename { .. } => "Ganti Nama",
            };
            draw_name_popup(f, title, input, error.as_deref());
        }
        AppMode::DeletePopUp { name } => draw_delete_popup(f, name),
        AppMode::UnsavedPopUp { .. } => draw_unsaved_popup(f, app),
        AppMode::SaveFailedPopUp { message } => draw_save_failed_popup(f, message),
    }
}

fn draw_too_small(f: &mut Frame, app: &App) {
    let area = f.area();
    let mut lines = vec![
        Line::raw("Terminal terlalu kecil").yellow().bold(),
        Line::raw(format!(
            "Perlu {}x{}, sekarang {}x{}.",
            ScreenSize::MIN_WIDTH,
            ScreenSize::MIN_HEIGHT,
            area.width,
            area.height
        )),
    ];
    // Pilihan di popup-nya tidak terlihat, jadi jelaskan kenapa Zap belum keluar.
    if let AppMode::UnsavedPopUp { .. } = app.mode {
        lines.push(Line::raw(
            "Ada editan yang belum disimpan. Perbesar terminal untuk memilih.",
        ));
    }
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), area);
}

fn draw_url_bar(f: &mut Frame, app: &mut App, area: Rect) {
    let (label, label_width) = match app.status {
        AppStatus::Loading { .. } => ("Mengirim", 8),
        _ => ("Kirim", 5),
    };
    let outcome = hidden_outcome(app);
    let outcome_width = u16::try_from(outcome.width()).unwrap_or(u16::MAX);
    // Satu spasi pemisah di kiri label dan dua di kanannya.
    let [left, outcome_area, right] = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Length(outcome_width),
        Constraint::Length(label_width + 3),
    ])
    .areas(area);

    let focused = app.focus == Focus::UrlBar;
    let marker = if focused { "> " } else { "  " };
    let method = app.draft.method.to_ascii_uppercase();
    let color = method_color(&method);
    let method = Line::from(vec![
        Span::raw(marker).yellow().bold(),
        Span::raw(format!("{:<8} ", format!("{method} ▾")))
            .fg(color)
            .bold(),
    ]);
    let [method_area, url_area] = Layout::horizontal([
        Constraint::Length(u16::try_from(method.width()).unwrap_or(u16::MAX)),
        Constraint::Fill(1),
    ])
    .areas(left);

    let (url, cursor) = if focused {
        app.draft.url.view(usize::from(url_area.width))
    } else {
        (app.draft.url.text(), 0)
    };
    let url = if url.is_empty() {
        Span::raw("Ketik URL").fg(BAR_DIM)
    } else {
        Span::raw(url)
    };

    let bar = Style::new().fg(BAR_FG).bg(BAR_BG);
    f.buffer_mut().set_style(area, bar);
    f.render_widget(method, method_area);
    f.render_widget(outcome, outcome_area);
    f.render_widget(url, url_area);
    if focused && matches!(app.mode, AppMode::Normal) && !url_area.is_empty() {
        let column = u16::try_from(cursor).unwrap_or(u16::MAX);
        f.set_cursor_position((url_area.x.saturating_add(column), url_area.y));
    }
    f.render_widget(
        Line::from(vec![Span::raw(" "), Span::raw(label).cyan().bold()]),
        right,
    );
}

/// Hasil pengiriman terakhir, kalau panel Response sedang tidak tampil.
fn hidden_outcome(app: &App) -> Span<'static> {
    if app.screen != ScreenSize::Compact || app.compact_panel() == Focus::Response {
        return Span::default();
    }
    match (&app.status, &app.active_response) {
        (AppStatus::Error { .. }, _) => Span::raw(" gagal ").red().bold(),
        (AppStatus::Idle, Some(response)) => {
            // Kodenya saja, karena keterangannya bisa panjang.
            let code = response.status.split(' ').next().unwrap_or_default();
            Span::raw(format!(" {code} "))
                .fg(status_color(&response.status))
                .bold()
        }
        _ => Span::default(),
    }
}

fn draw_collection(f: &mut Frame, app: &mut App, area: Rect) {
    let title = vec![Span::raw("Collection")];
    let block = panel(title, app.focus == Focus::Collection);

    if app.saved_requests.is_empty() {
        let text = vec![
            Line::default(),
            Line::raw("Belum ada request."),
            Line::default(),
            Line::from(vec![
                Span::raw("^S").bold(),
                Span::raw(" menyimpan yang sedang dibuka.").fg(DIM),
            ]),
        ];
        let paragraph = Paragraph::new(text)
            .wrap(Wrap { trim: false })
            .block(block.padding(Padding::horizontal(1)));
        f.render_widget(paragraph, area);
        return;
    }

    let row_width = usize::from(block.inner(area).width);
    let items: Vec<ListItem> = app
        .saved_requests
        .iter()
        .enumerate()
        .map(|(i, (name, saved))| collection_row(name, saved, i == app.selected_index, row_width))
        .collect();
    let list = List::new(items)
        .block(block)
        .highlight_style(Style::new().bg(BAR_BG));

    app.collection_state.select(Some(app.selected_index));
    f.render_stateful_widget(list, area, &mut app.collection_state);
}

fn collection_row<'a>(
    name: &str,
    saved: &SavedRequest,
    selected: bool,
    width: usize,
) -> ListItem<'a> {
    let method = saved.method.to_ascii_uppercase();
    let method_width = Span::raw(method.as_str()).width();
    // Yang tetap: spasi tepi (2), penanda (2), dan jarak minimal sebelum method (1).
    let name = cut_to_width(name, width.saturating_sub(method_width + 5));
    let gap = width.saturating_sub(Span::raw(name.as_str()).width() + method_width + 4);

    let marker = if selected { "> " } else { "  " };
    let name = if selected {
        Span::raw(name).fg(BAR_FG).bold()
    } else {
        Span::raw(name)
    };
    let color = method_color(&method);

    ListItem::new(Line::from(vec![
        Span::raw(" "),
        Span::raw(marker).yellow().bold(),
        name,
        Span::raw(" ".repeat(gap)),
        Span::raw(method).fg(color),
    ]))
}

/// Potong `text` supaya lebarnya di layar paling banyak `width`, tanpa membelah karakter.
fn cut_to_width(text: &str, width: usize) -> String {
    let mut used = 0;
    Span::raw(text)
        .styled_graphemes(Style::new())
        .map(|grapheme| grapheme.symbol)
        .take_while(|symbol| {
            used += Span::raw(*symbol).width();
            used <= width
        })
        .collect()
}

fn draw_request(f: &mut Frame, app: &mut App, area: Rect) {
    let json_error = app.draft.json_error_line();
    let draft = &app.draft;
    let name = draft.name.as_deref().unwrap_or("tanpa nama");
    // Nama panjang dipotong di sini, supaya tanda `*` tidak ikut terpotong.
    let name = cut_to_width(name, usize::from(area.width).saturating_sub(20));
    let mark = if draft.is_modified() { " *" } else { "" };
    let title = vec![Span::raw("Request · "), Span::raw(name), Span::raw(mark)];
    let focused = matches!(app.focus, Focus::Request | Focus::RequestContent);
    let mut block = panel(title, focused).padding(Padding::horizontal(1));
    if let Some(warning) = request_warning(app.request_tab, json_error, draft.ignores_header()) {
        // Di garis bawah panel, supaya tidak mengambil ruang isian.
        let mut warning = format!(" ! {warning} ");
        if Span::raw(warning.as_str()).width() + 2 > usize::from(area.width) {
            // Bagian setelah koma hanya penjelasan.
            warning = warning
                .split(',')
                .next()
                .map_or_else(String::new, |short| format!("{short} "));
        }
        block = block.title_bottom(Line::raw(warning).red().bold().right_aligned());
    }
    let inner = block.inner(area);
    f.render_widget(block, area);

    let [tabs_area, content_area] =
        Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(inner);
    let tabs = RequestTab::ALL.map(|tab| (tab.label(), tab == app.request_tab));
    f.render_widget(tab_row(&tabs), tabs_area);

    let content_area = indented(content_area);
    let in_content = app.focus == Focus::RequestContent;
    let show_cursor = in_content && matches!(app.mode, AppMode::Normal);
    if let Some(table) = app.draft.table_mut(app.request_tab) {
        draw_pairs(f, table, content_area, in_content, show_cursor);
    } else if app.request_tab == RequestTab::Body {
        draw_body(f, &app.draft.body, content_area, in_content, show_cursor);
    } else {
        draw_auth(
            f,
            &mut app.draft.auth,
            content_area,
            in_content,
            show_cursor,
        );
    }
}

/// Garis bawah panel hanya muat satu peringatan. Yang menyangkut tab ini didahulukan.
fn request_warning(
    tab: RequestTab,
    json_error: Option<usize>,
    ignores_header: bool,
) -> Option<String> {
    let json = json_error.map(|line| format!("JSON tidak valid di baris {line}"));
    let header =
        ignores_header.then(|| "Header Authorization diabaikan, Auth yang dipakai".to_string());
    match tab {
        RequestTab::Headers | RequestTab::Auth => header.or(json),
        RequestTab::Body | RequestTab::Query => json.or(header),
    }
}

fn draw_auth(f: &mut Frame, auth: &mut AuthEditor, area: Rect, focused: bool, show_cursor: bool) {
    let kind = auth.kind();
    let active_row = auth.row();
    let fields = auth.fields_mut();

    // Jarak dan saran hanya dipakai kalau semua isian tetap muat.
    let spacing = u16::from(usize::from(area.height) >= fields.len() + 4);
    let [kind_area, _, fields_area] = Layout::vertical([
        // Panel yang terlalu pendek mengikuti baris aktif.
        Constraint::Length(u16::from(area.height > 1 || active_row == 0)),
        Constraint::Length(spacing),
        Constraint::Fill(1),
    ])
    .areas(area);

    let [label_area, value_area] = auth_columns(kind_area);
    let active = focused && active_row == 0;
    f.render_widget(auth_label("Jenis", active), label_area);
    let value = Line::from(vec![
        Span::raw("‹ ").fg(DIM),
        Span::raw(kind.label()).bold(),
        Span::raw(" ›").fg(DIM),
    ]);
    f.render_widget(value, value_area);

    let field_count = fields.len();
    let first = active_row.saturating_sub(usize::from(fields_area.height).max(1));
    for ((index, (label, input)), row_area) in fields
        .into_iter()
        .enumerate()
        .skip(first)
        .zip(fields_area.rows())
    {
        let [label_area, value_area] = auth_columns(row_area);
        let active = focused && index + 1 == active_row;
        f.render_widget(auth_label(label, active), label_area);
        draw_cell(f, input, value_area, active, show_cursor);
    }

    if spacing > 0 && kind != AuthKind::None {
        // Dua spasi, sejajar dengan label.
        let hint = "  Simpan rahasia di environment, bukan di sini.";
        let row = fields_area.rows().nth(field_count + 1);
        f.render_widget(Line::raw(hint).fg(DIM), row.unwrap_or_default());
    }
}

fn auth_columns(area: Rect) -> [Rect; 2] {
    Layout::horizontal([Constraint::Length(9), Constraint::Fill(1)]).areas(area)
}

/// Label isian. Yang aktif ditandai `>`, jadi tidak bergantung pada warna.
fn auth_label(label: &str, active: bool) -> Line<'_> {
    if active {
        Line::from(vec![Span::raw("> "), Span::raw(label)])
            .yellow()
            .bold()
    } else {
        Line::from(vec![Span::raw("  "), Span::raw(label)]).fg(DIM)
    }
}

fn draw_body(f: &mut Frame, body: &BodyEditor, area: Rect, focused: bool, show_cursor: bool) {
    f.render_widget(body.widget(), area);
    if body.is_empty() {
        let hint = if focused {
            "Ketik body"
        } else {
            "Tidak ada body."
        };
        f.render_widget(Line::raw(hint).fg(DIM), area);
    }
    if show_cursor && !area.is_empty() {
        f.set_cursor_position(body.cursor_position(area));
    }
}

fn draw_pairs(f: &mut Frame, table: &mut PairEditor, area: Rect, focused: bool, show_cursor: bool) {
    // Kalau hanya muat satu baris, judul kolom yang mengalah supaya isinya tetap terlihat.
    let header_height = u16::from(area.height > 1);
    let [header_area, rows_area] =
        Layout::vertical([Constraint::Length(header_height), Constraint::Fill(1)]).areas(area);
    let columns =
        Layout::horizontal([Constraint::Length(area.width / 3), Constraint::Fill(1)]).spacing(1);

    let [name_header, value_header] = columns.areas(header_area);
    f.render_widget(Line::raw("Nama").fg(DIM), name_header);
    f.render_widget(Line::raw("Nilai").fg(DIM), value_header);

    let first = table.scroll_to_active(usize::from(rows_area.height));
    let (active_row, active_column) = table.active();
    let rows = table.rows_mut();
    let last = rows.len().saturating_sub(1);

    for ((index, pair), row_area) in rows
        .iter_mut()
        .enumerate()
        .skip(first)
        .zip(rows_area.rows())
    {
        let [name_area, value_area] = columns.areas(row_area);
        let active = (focused && index == active_row).then_some(active_column);
        let name_active = active == Some(Column::Name);
        draw_cell(f, &mut pair.name, name_area, name_active, show_cursor);
        if index == last && !name_active && pair.name.text().is_empty() {
            f.render_widget(Line::raw("tambah").fg(BAR_DIM), indented(name_area));
        }
        let value_active = active == Some(Column::Value);
        draw_cell(f, &mut pair.value, value_area, value_active, show_cursor);
    }
}

/// Satu sel tabel. Hanya sel aktif yang menggulir teksnya mengikuti kursor.
fn draw_cell(f: &mut Frame, input: &mut TextInput, area: Rect, active: bool, show_cursor: bool) {
    f.buffer_mut()
        .set_style(area, Style::new().fg(BAR_FG).bg(BAR_BG));
    let area = indented(area);
    if !active {
        f.render_widget(Line::raw(input.text()), area);
        return;
    }

    let (text, cursor) = input.view(usize::from(area.width));
    f.render_widget(Line::raw(text), area);
    if show_cursor && !area.is_empty() {
        let column = u16::try_from(cursor).unwrap_or(u16::MAX);
        f.set_cursor_position((area.x.saturating_add(column), area.y));
    }
}

fn draw_response(f: &mut Frame, app: &mut App, area: Rect) {
    let mut title = vec![Span::raw("Response")];
    match &app.status {
        AppStatus::Loading { started } => {
            let seconds = format!("{:.1}", started.elapsed().as_secs_f32()).replace('.', ",");
            title.push(Span::raw(" · "));
            title.push(Span::raw(format!("mengirim {seconds} dtk")).yellow());
        }
        AppStatus::Error { .. } => {
            title.push(Span::raw(" · "));
            title.push(Span::raw("gagal").red());
        }
        AppStatus::Idle => {
            if let Some(response) = &app.active_response {
                title.push(Span::raw(" · "));
                title.push(Span::raw(response.status.as_str()).fg(status_color(&response.status)));
                title.push(Span::raw(format!(
                    " · {} ms",
                    response.duration.as_millis()
                )));
            }
        }
    }
    let block = panel(title, app.focus == Focus::Response).padding(Padding::horizontal(1));
    let inner = block.inner(area);
    f.render_widget(block, area);

    match &app.status {
        AppStatus::Loading { .. } => {
            f.render_widget(Line::raw("Menunggu response.").fg(DIM), indented(inner));
        }
        AppStatus::Error { message, hint } => {
            let mut lines: Vec<Line> = message.lines().map(|line| Line::raw(line).red()).collect();
            if let Some(hint) = hint {
                lines.push(Line::default());
                lines.push(Line::raw(*hint).fg(DIM));
            }
            let paragraph = Paragraph::new(lines).wrap(Wrap { trim: false });
            f.render_widget(paragraph, indented(inner));
        }
        AppStatus::Idle if app.active_response.is_some() => draw_response_tabs(f, app, inner),
        AppStatus::Idle => f.render_widget(
            Line::raw("Response akan tampil di sini.").fg(DIM),
            indented(inner),
        ),
    }
}

fn draw_response_tabs(f: &mut Frame, app: &mut App, area: Rect) {
    let [tabs_area, content_area] =
        Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(area);
    let tabs = ResponseTab::ALL.map(|tab| (tab.label(), tab == app.response_tab));
    f.render_widget(tab_row(&tabs), tabs_area);

    draw_response_content(f, app, indented(content_area));
}

fn draw_response_content(f: &mut Frame, app: &mut App, area: Rect) {
    let Some(response) = &app.active_response else {
        return;
    };
    let text = app.response_tab.text(response);
    let (width, height) = (usize::from(area.width), usize::from(area.height));

    let rows = match app.response_rows.take() {
        Some(rows) if rows.width() == width => rows,
        _ => WrappedRows::new(&text, width),
    };
    app.max_scroll = rows.max_scroll(height);
    // Panel yang membesar bisa membuat posisi lama melewati akhir isi.
    app.scroll_position = app.scroll_position.min(app.max_scroll);

    let lines: Vec<Line> = rows
        .visible(&text, app.scroll_position, height)
        .map(|(starts_line, row)| match app.response_tab {
            ResponseTab::Headers if starts_line => header_line(row),
            _ => Line::raw(row),
        })
        .collect();
    f.render_widget(Paragraph::new(lines), area);
    app.response_rows = Some(rows);
}

// Nama header diberi warna. Di panel sempit, nama yang panjang bisa terpotong sebelum titik dua.
fn header_line(row: &str) -> Line<'_> {
    let (name, value) = row.split_at(row.find(':').unwrap_or(row.len()));
    Line::from(vec![Span::raw(name).cyan(), Span::raw(value)])
}

fn draw_status_bar(f: &mut Frame, app: &App, area: Rect) {
    let name = app
        .active_environment()
        .map_or("None", |environment| environment.name.as_str());
    let env = Line::from(format!(" Env: {name}")).cyan().bold();

    // Petunjuk diberi jarak minimal dua sel dari nama environment dan satu dari tepi kanan.
    let env_width = u16::try_from(env.width()).unwrap_or(u16::MAX);
    let [env_area, hints_area] =
        Layout::horizontal([Constraint::Length(env_width), Constraint::Fill(1)]).areas(area);
    let available = usize::from(hints_area.width).saturating_sub(3);

    if let Some(notice) = &app.notice {
        let text = cut_to_width(&notice.text, available);
        let color = if notice.is_error {
            Color::LightRed
        } else {
            Color::Green
        };
        f.buffer_mut()
            .set_style(area, Style::new().fg(BAR_FG).bg(BAR_BG));
        f.render_widget(env, env_area);
        f.render_widget(
            Line::from(format!("{text} "))
                .fg(color)
                .bold()
                .right_aligned(),
            hints_area,
        );
        return;
    }

    let mut spans: Vec<Span> = Vec::new();
    let mut used = 0;
    for (key, action) in status_hints(app) {
        let separator = if spans.is_empty() { "" } else { "  " };
        let key = Span::raw(key).fg(BAR_FG).bold();
        let action = Span::raw(format!(" {action}")).fg(BAR_DIM);
        used += separator.len() + key.width() + action.width();
        // Daftar sudah urut prioritas, jadi sisanya dibuang dari sini.
        if used > available {
            break;
        }
        spans.extend([Span::raw(separator), key, action]);
    }
    spans.push(Span::raw(" "));

    f.buffer_mut()
        .set_style(area, Style::new().fg(BAR_FG).bg(BAR_BG));
    f.render_widget(env, env_area);
    f.render_widget(Line::from(spans).right_aligned(), hints_area);
}

/// Tombol yang berlaku saat ini, dari yang paling penting.
fn status_hints(app: &App) -> Vec<(&'static str, &'static str)> {
    match app.mode {
        AppMode::Normal => {}
        AppMode::EnvPopUp | AppMode::MethodPopUp => {
            return vec![("j/k", "pilih"), ("Enter", "pakai"), ("Esc", "batal")];
        }
        AppMode::NamePopUp { .. } => return vec![("Enter", "simpan"), ("Esc", "batal")],
        AppMode::UnsavedPopUp { .. } => {
            return vec![("s", "simpan"), ("b", "buang"), ("Esc", "batal")];
        }
        AppMode::DeletePopUp { .. } => return vec![("y", "hapus"), ("Esc", "batal")],
        AppMode::SaveFailedPopUp { .. } => return vec![("Esc", "tutup")],
    }

    let mut hints = Vec::new();
    if let AppStatus::Loading { .. } = app.status {
        hints.push(("Esc", "berhenti menunggu"));
    }
    match app.focus {
        Focus::UrlBar => {}
        Focus::Collection => {
            if !app.saved_requests.is_empty() {
                hints.extend([
                    ("Enter", "buka"),
                    ("j/k", "pilih"),
                    ("d", "hapus"),
                    ("r", "ganti nama"),
                ]);
            }
        }
        Focus::Request => {
            hints.extend([("h/l", "tab"), ("Enter", "isi")]);
        }
        // Di editor, Enter adalah isian. Jalan keluarnya harus terlihat di layar sempit juga.
        Focus::RequestContent if app.request_tab == RequestTab::Body => {
            hints.push(("Tab", "keluar editor"));
        }
        Focus::RequestContent if app.request_tab == RequestTab::Auth => {
            if app.draft.auth.row() == 0 {
                hints.push(("h/l", "jenis"));
            }
            hints.push(("Enter", "lanjut"));
        }
        Focus::RequestContent => {
            hints.extend([("Enter", "lanjut"), ("^D", "hapus baris")]);
        }
        Focus::Response => {
            if app.response_scrollable() {
                hints.push(("j/k", "gulir"));
            }
            if app.active_response.is_some() {
                hints.extend([("h/l", "tab"), ("y", "salin")]);
            }
        }
    }
    let general = [
        ("^J", "kirim"),
        ("^S", "simpan"),
        ("^N", "baru"),
        ("^E", "env"),
        ("Tab", "pindah"),
        ("^C", "keluar"),
        ("^T", "method"),
    ];
    // Di layar kecil, panel lain hanya bisa dicapai lewat Tab, jadi tombol itu didahulukan.
    let compact = [
        ("^J", "kirim"),
        ("^S", "simpan"),
        ("Tab", "pindah"),
        ("^C", "keluar"),
        ("^N", "baru"),
        ("^E", "env"),
        ("^T", "method"),
    ];
    for (key, action) in if app.screen == ScreenSize::Compact {
        compact
    } else {
        general
    } {
        // Yang sudah punya keterangan khusus di atas tidak diulang.
        if hints.iter().all(|(shown, _)| *shown != key) {
            hints.push((key, action));
        }
    }
    hints
}

fn draw_env_popup(f: &mut Frame, app: &App) {
    let names: Vec<Span> = std::iter::once("None")
        .chain(app.environments.iter().map(|e| e.name.as_str()))
        .map(Span::raw)
        .collect();
    let area = f.area().centered(
        Constraint::Length(40),
        Constraint::Length(popup_height(names.len())),
    );
    draw_popup(f, area, "Pilih Environment", names, app.popup_index);
}

fn draw_method_popup(f: &mut Frame, app: &App) {
    let names: Vec<Span> = HttpMethod::ALL
        .iter()
        .map(|method| Span::raw(method.as_str()).fg(method_color(method.as_str())))
        .collect();
    // Tepat di bawah method di URL bar.
    let area = Rect::new(0, 1, 16, popup_height(names.len())).intersection(f.area());
    draw_popup(f, area, "Method", names, app.popup_index);
}

/// Tinggi popup untuk `rows` baris, termasuk border.
fn popup_height(rows: usize) -> u16 {
    u16::try_from(rows + 2).unwrap_or(u16::MAX)
}

fn draw_popup(f: &mut Frame, area: Rect, title: &str, rows: Vec<Span>, selected: usize) {
    let items: Vec<ListItem> = rows
        .into_iter()
        .enumerate()
        .map(|(i, name)| {
            let line = if i == selected {
                Line::from(vec![
                    Span::raw(" > ").yellow().bold(),
                    name.fg(BAR_FG).bold(),
                ])
            } else {
                Line::from(vec![Span::raw("   "), name])
            };
            ListItem::new(line)
        })
        .collect();

    let list = List::new(items)
        .block(popup_block(title, Color::Cyan))
        .highlight_style(Style::new().bg(BAR_BG));
    let mut state = ListState::default().with_selected(Some(selected));

    f.render_widget(Clear, area);
    f.render_stateful_widget(list, area, &mut state);
}

fn draw_name_popup(f: &mut Frame, title: &str, input: &mut TextInput, error: Option<&str>) {
    let inner = draw_message_box(f, title, Color::Cyan, 4);
    let [_, name_row, error_row, _] = Layout::vertical([Constraint::Length(1); 4]).areas(inner);
    let [label_area, input_area] =
        Layout::horizontal([Constraint::Length(6), Constraint::Fill(1)]).areas(name_row);
    let [_, error_area] =
        Layout::horizontal([Constraint::Length(6), Constraint::Fill(1)]).areas(error_row);

    let (text, cursor) = input.view(usize::from(input_area.width));
    f.render_widget(Line::raw("Nama").yellow().bold(), label_area);
    f.render_widget(
        Paragraph::new(text).style(Style::new().fg(BAR_FG).bg(BAR_BG)),
        input_area,
    );
    if let Some(error) = error {
        f.render_widget(Line::from(format!("! {error}")).red().bold(), error_area);
    }
    if !input_area.is_empty() {
        let column = u16::try_from(cursor).unwrap_or(u16::MAX);
        f.set_cursor_position((input_area.x.saturating_add(column), input_area.y));
    }
}

fn draw_unsaved_popup(f: &mut Frame, app: &App) {
    let inner = draw_message_box(f, "Belum Disimpan", Color::Yellow, 5);
    let [_, text_area, keys_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(3),
        Constraint::Length(1),
    ])
    .areas(inner);

    let text = match &app.draft.name {
        Some(name) => Line::from(vec![
            Span::raw("Perubahan pada "),
            Span::raw(cut_to_width(name, 60)).bold(),
            Span::raw(" belum disimpan."),
        ]),
        None => Line::raw("Request baru ini belum disimpan."),
    };
    let keys = Line::from(vec![
        Span::raw("s").bold(),
        Span::raw(" simpan    "),
        Span::raw("b").bold(),
        Span::raw(" buang    "),
        Span::raw("Esc").bold(),
        Span::raw(" batal"),
    ]);
    f.render_widget(Paragraph::new(text).wrap(Wrap { trim: true }), text_area);
    f.render_widget(keys, keys_area);
}

fn draw_delete_popup(f: &mut Frame, name: &str) {
    let inner = draw_message_box(f, "Hapus Request", Color::Red, 5);
    let [_, text_area, keys_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(3),
        Constraint::Length(1),
    ])
    .areas(inner);

    let text = Line::from(vec![
        Span::raw("Hapus "),
        Span::raw(cut_to_width(name, 60)).bold(),
        Span::raw("? Tidak bisa dibatalkan."),
    ]);
    let keys = Line::from(vec![
        Span::raw("y").bold(),
        Span::raw(" hapus    "),
        Span::raw("Esc").bold(),
        Span::raw(" batal"),
    ]);
    f.render_widget(Paragraph::new(text).wrap(Wrap { trim: true }), text_area);
    f.render_widget(keys, keys_area);
}

fn draw_save_failed_popup(f: &mut Frame, message: &str) {
    let inner = draw_message_box(f, "Gagal Menyimpan", Color::Red, 8);
    let text = vec![
        Line::raw(message).red(),
        Line::default(),
        Line::raw("Isi layar tidak berubah. Tekan Esc untuk kembali."),
    ];
    f.render_widget(Paragraph::new(text).wrap(Wrap { trim: true }), inner);
}

/// Popup di tengah layar dengan `rows` baris isi. Mengembalikan area isinya.
fn draw_message_box(f: &mut Frame, title: &str, color: Color, rows: usize) -> Rect {
    let area = f.area().centered(
        Constraint::Length(50),
        Constraint::Length(popup_height(rows)),
    );
    let block = popup_block(title, color).padding(Padding::horizontal(2));
    let inner = block.inner(area);
    f.render_widget(Clear, area);
    f.render_widget(block, area);
    inner
}

fn popup_block(title: &str, color: Color) -> Block<'static> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(color))
        .title(Line::from(vec![
            Span::raw("─").fg(color),
            Span::raw(format!(" {title} ")).fg(color).bold(),
        ]))
}

/// Kotak panel. Panel yang fokus ditandai `>` di judulnya, jadi tidak bergantung pada warna.
fn panel<'a>(title: Vec<Span<'a>>, focused: bool) -> Block<'a> {
    let (border, text) = if focused {
        (Color::Yellow, Color::Yellow)
    } else {
        (DIM, Color::Gray)
    };
    let marker = if focused { "> " } else { "" };

    let mut spans = vec![Span::raw("─").fg(border), Span::raw(" "), Span::raw(marker)];
    spans.extend(title);
    spans.push(Span::raw(" "));

    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(border))
        // Span yang punya warna sendiri, misalnya status, tetap memakai warnanya.
        .title(Line::from(spans).fg(text).bold())
}

/// Baris tab. Tab aktif diberi kurung, tab lain diberi spasi selebar kurung.
fn tab_row(tabs: &[(&str, bool)]) -> Line<'static> {
    let mut spans = Vec::new();
    for (label, active) in tabs {
        if !spans.is_empty() {
            spans.push(Span::raw(" "));
        }
        spans.push(if *active {
            Span::raw(format!("[{label}]")).cyan().bold()
        } else {
            Span::raw(format!(" {label} ")).fg(DIM)
        });
    }
    Line::from(spans)
}

/// Isi panel menjorok satu sel, sejajar dengan teks di dalam kurung tab.
fn indented(area: Rect) -> Rect {
    Block::new().padding(Padding::left(1)).inner(area)
}

fn method_color(method: &str) -> Color {
    match method {
        "GET" => Color::Green,
        "POST" => Color::Yellow,
        "PUT" | "PATCH" => Color::Cyan,
        "DELETE" => Color::Red,
        _ => Color::Gray,
    }
}

fn status_color(status: &str) -> Color {
    match status.chars().next() {
        Some('2') => Color::Green,
        Some('3') => Color::Cyan,
        Some('4' | '5') => Color::Red,
        _ => Color::Gray,
    }
}
