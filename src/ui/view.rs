//! Semua gambar layar kerja. Satu fungsi kecil untuk tiap bagian.

use super::app::{App, AppMode, AppStatus, Focus, RequestTab, ResponseTab};
use super::wrap::WrappedRows;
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
    let [url_area, body_area, status_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .areas(f.area());

    let sidebar_width = (body_area.width / 4).clamp(24, 30);
    let [collection_area, main_area] =
        Layout::horizontal([Constraint::Length(sidebar_width), Constraint::Fill(1)])
            .areas(body_area);
    let [request_area, response_area] =
        Layout::vertical([Constraint::Percentage(45), Constraint::Fill(1)]).areas(main_area);

    draw_url_bar(f, app, url_area);
    draw_collection(f, app, collection_area);
    draw_request(f, app, request_area);
    draw_response(f, app, response_area);
    draw_status_bar(f, app, status_area);

    if let AppMode::EnvPopUp = app.mode {
        draw_env_popup(f, app);
    }
}

fn draw_url_bar(f: &mut Frame, app: &App, area: Rect) {
    let (label, label_width) = match app.status {
        AppStatus::Loading { .. } => ("Mengirim", 8),
        _ => ("Kirim", 5),
    };
    // Satu spasi pemisah di kiri label dan dua di kanannya.
    let [left, right] =
        Layout::horizontal([Constraint::Fill(1), Constraint::Length(label_width + 3)]).areas(area);

    let saved = app.opened.as_ref().map(|opened| &opened.request);
    let method = saved.map_or_else(|| "GET".to_string(), |s| s.method.to_ascii_uppercase());
    let marker = if app.focus == Focus::UrlBar {
        "> "
    } else {
        "  "
    };
    let url = match saved {
        Some(saved) => Span::raw(saved.url.as_str()),
        None => Span::raw("Belum ada request yang dibuka").fg(BAR_DIM),
    };
    let line = Line::from(vec![
        Span::raw(marker).yellow().bold(),
        Span::raw(format!("{:<8} ", format!("{method} ▾")))
            .fg(method_color(&method))
            .bold(),
        url,
    ]);

    let bar = Style::new().fg(BAR_FG).bg(BAR_BG);
    f.buffer_mut().set_style(area, bar);
    f.render_widget(line, left);
    f.render_widget(
        Line::from(vec![Span::raw(" "), Span::raw(label).cyan().bold()]),
        right,
    );
}

fn draw_collection(f: &mut Frame, app: &mut App, area: Rect) {
    let title = vec![Span::raw("Collection")];
    let block = panel(title, app.focus == Focus::Collection);

    if app.saved_requests.is_empty() {
        let text = vec![
            Line::default(),
            Line::raw("Belum ada request."),
            Line::default(),
            Line::raw("Kirim dengan zap req, lalu simpan dengan zap save <nama>.").fg(DIM),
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

fn draw_request(f: &mut Frame, app: &App, area: Rect) {
    let mut title = vec![Span::raw("Request")];
    if let Some(opened) = &app.opened {
        title.push(Span::raw(" · "));
        title.push(Span::raw(opened.name.as_str()));
    }
    let block = panel(title, app.focus == Focus::Request).padding(Padding::horizontal(1));
    let inner = block.inner(area);
    f.render_widget(block, area);

    let [tabs_area, content_area] =
        Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(inner);
    let tabs = RequestTab::ALL.map(|tab| (tab.label(), tab == app.request_tab));
    f.render_widget(tab_row(&tabs), tabs_area);

    let content_area = indented(content_area);
    let saved = app.opened.as_ref().map(|opened| &opened.request);
    match (app.request_tab, saved) {
        (RequestTab::Query | RequestTab::Auth, _) => {
            f.render_widget(Line::raw("Belum tersedia.").fg(DIM), content_area);
        }
        (RequestTab::Headers, Some(saved)) if saved.headers.is_empty() => {
            f.render_widget(Line::raw("Tidak ada header.").fg(DIM), content_area);
        }
        (RequestTab::Headers, Some(saved)) => {
            let lines: Vec<Line> = saved
                .headers
                .iter()
                .map(|header| Line::raw(header.as_str()))
                .collect();
            f.render_widget(Paragraph::new(lines), content_area);
        }
        (RequestTab::Body, Some(saved)) => match saved.body.as_deref() {
            Some(body) if !body.is_empty() => {
                f.render_widget(Paragraph::new(body), content_area);
            }
            _ => f.render_widget(Line::raw("Tidak ada body.").fg(DIM), content_area),
        },
        (RequestTab::Headers | RequestTab::Body, None) => {}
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

    let content_area = indented(content_area);
    match app.response_tab {
        ResponseTab::Body => draw_response_body(f, app, content_area),
        ResponseTab::Headers => {
            f.render_widget(Line::raw("Belum tersedia.").fg(DIM), content_area);
        }
    }
}

fn draw_response_body(f: &mut Frame, app: &mut App, area: Rect) {
    let Some(response) = &app.active_response else {
        return;
    };
    let body = response.body.as_str();
    let (width, height) = (usize::from(area.width), usize::from(area.height));

    let rows = match app.response_rows.take() {
        Some(rows) if rows.width() == width => rows,
        _ => WrappedRows::new(body, width),
    };
    app.max_scroll = rows.max_scroll(height);
    // Panel yang membesar bisa membuat posisi lama melewati akhir isi.
    app.scroll_position = app.scroll_position.min(app.max_scroll);

    let lines: Vec<Line> = rows
        .visible(body, app.scroll_position, height)
        .map(Line::raw)
        .collect();
    f.render_widget(Paragraph::new(lines), area);
    app.response_rows = Some(rows);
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
    if let AppMode::EnvPopUp = app.mode {
        return vec![("j/k", "pilih"), ("Enter", "pakai"), ("Esc", "batal")];
    }

    let mut hints = Vec::new();
    if let AppStatus::Loading { .. } = app.status {
        hints.push(("Esc", "berhenti menunggu"));
    }
    match app.focus {
        Focus::UrlBar => {}
        Focus::Collection => {
            if !app.saved_requests.is_empty() {
                hints.extend([("Enter", "buka"), ("j/k", "pilih")]);
            }
        }
        Focus::Request => hints.push(("h/l", "tab")),
        Focus::Response => {
            if app.response_scrollable() {
                hints.push(("j/k", "gulir"));
            }
            if app.active_response.is_some() {
                hints.push(("h/l", "tab"));
            }
        }
    }
    hints.extend([
        ("^J", "kirim"),
        ("^E", "env"),
        ("Tab", "pindah"),
        ("^C", "keluar"),
    ]);
    hints
}

fn draw_env_popup(f: &mut Frame, app: &App) {
    let names = std::iter::once("None").chain(app.environments.iter().map(|e| e.name.as_str()));
    let items: Vec<ListItem> = names
        .enumerate()
        .map(|(i, name)| {
            let line = if i == app.popup_scroll_index {
                Line::from(vec![
                    Span::raw(" > ").yellow().bold(),
                    Span::raw(name).fg(BAR_FG).bold(),
                ])
            } else {
                Line::from(vec![Span::raw("   "), Span::raw(name)])
            };
            ListItem::new(line)
        })
        .collect();

    // Dua baris tambahan untuk border.
    let height = u16::try_from(items.len() + 2).unwrap_or(u16::MAX);
    let area = f
        .area()
        .centered(Constraint::Length(40), Constraint::Length(height));
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().cyan())
        .title(Line::from(vec![
            Span::raw("─").cyan(),
            Span::raw(" Pilih Environment ").cyan().bold(),
        ]));
    let list = List::new(items)
        .block(block)
        .highlight_style(Style::new().bg(BAR_BG));
    let mut state = ListState::default().with_selected(Some(app.popup_scroll_index));

    f.render_widget(Clear, area);
    f.render_stateful_widget(list, area, &mut state);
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
