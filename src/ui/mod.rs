pub mod app;

use crate::cli::HttpMethod;
use crate::ui::app::ActivePanel;
use crate::{core::request::ZapRequest, ui::app::AppStatus};
use app::App;
use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::widgets::BorderType;
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    widgets::{Block, Borders, List, ListItem, Paragraph},
};
use std::io;
use std::sync::mpsc;
use std::thread;

pub fn run_app(
    saved_requests: Vec<(String, crate::core::storage::SavedRequest)>,
) -> Result<(), Box<dyn std::error::Error>> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new(saved_requests);

    // Buat Channel untuk menerima hasil dari thread pekerja
    let (tx, rx) = mpsc::channel();

    // Event loop utama
    loop {
        // Cek apakah ada balasan dari kotak surat (Thread) tanpa menunggu (non-blocking)
        if let Ok(result) = rx.try_recv() {
            match result {
                Ok(response) => {
                    app.active_response = Some(response);
                    app.status = AppStatus::Idle;
                }
                Err(err_msg) => {
                    app.status = AppStatus::Error(err_msg);
                }
            }
        }

        // Render UI
        terminal.draw(|f| draw_ui(f, &mut app))?;

        // Gunakan timeout pada poll agar kita tidak "nge-freeze" selamanya saat nunggu keyboard
        // Ini memastikan loop tetap berjalan meskipun nggak ada tombol yang dipencet
        if crossterm::event::poll(std::time::Duration::from_millis(50))? {
            // Baca input keyboard
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') => app.should_quit = true,

                    // Navigasi Panel
                    KeyCode::Tab | KeyCode::Left | KeyCode::Right => {
                        app.toggle_focus();
                    }
                    KeyCode::Char('1') => app.focus_list(),
                    KeyCode::Char('2') => app.focus_response(),

                    // Navigasi Scroll
                    KeyCode::Char('k') => match app.active_panel {
                        app::ActivePanel::List => app.move_up(),
                        app::ActivePanel::Response => app.scroll_up(),
                    },
                    KeyCode::Char('j') => match app.active_panel {
                        app::ActivePanel::List => app.move_down(),
                        app::ActivePanel::Response => app.scroll_down(),
                    },

                    // Enter untuk trigger request
                    KeyCode::Enter => {
                        // ENTER hanya berfungsi pada panel list
                        if let app::ActivePanel::List = app.active_panel {
                            app.reset_scroll();
                            if !app.saved_requests.is_empty() {
                                app.status = AppStatus::Loading;

                                // Ambil data dari list yang terpilih
                                let (_, saved_req) = &app.saved_requests[app.selected_index];

                                // Konversi SavedRequest ke ZapRequest
                                let method = match saved_req.method.as_str() {
                                    "GET" => HttpMethod::Get,
                                    "POST" => HttpMethod::Post,
                                    "PUT" => HttpMethod::Put,
                                    "DELETE" => HttpMethod::Delete,
                                    "PATCH" => HttpMethod::Patch,
                                    "HEAD" => HttpMethod::Head,
                                    "OPTIONS" => HttpMethod::Options,
                                    _ => HttpMethod::Get, // Default ke GET jika tidak dikenali
                                };

                                let zap_req = ZapRequest {
                                    method,
                                    url: saved_req.url.clone(),
                                    headers: saved_req.headers.clone(),
                                    body: saved_req.body.clone(),
                                };

                                let tx = tx.clone(); // Gandakan pengirim untuk dilempar ke thread

                                // Luncurkan Thread baru untuk eksekusi blocking!
                                thread::spawn(move || {
                                    // Eksekusi fungsi HTTP
                                    match zap_req.send(None) {
                                        Ok(res) => {
                                            let _ = tx.send(Ok(res));
                                        }
                                        Err(e) => {
                                            let _ = tx.send(Err(e.to_string()));
                                        }
                                    }
                                });
                            }
                        }
                    }
                    _ => {}
                }
            }
        }

        if app.should_quit {
            break;
        }
    }

    // Kembalikan terminal ke kondisi semula
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    Ok(())
}

fn draw_ui(f: &mut ratatui::Frame, app: &mut App) {
    // Bagi layar jadi dua secara horizontal (kiri 30%, kanan 70%)
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(30), Constraint::Percentage(70)])
        .split(f.area());

    // Panel Kiri: List of saved request
    let items: Vec<ListItem> = app
        .saved_requests
        .iter()
        .enumerate()
        .map(|(i, (name, req))| {
            let text = format!("{} ({})", name, req.method);
            let content = if i == app.selected_index {
                format!(">> {}", text)
            } else {
                format!("   {}", text)
            };
            ListItem::new(content)
        })
        .collect();

    // Highlight panel yang dipilih
    let (list_border_color, response_border_color) = match app.active_panel {
        ActivePanel::List => (Color::Yellow, Color::DarkGray),
        ActivePanel::Response => (Color::DarkGray, Color::Yellow),
    };

    let list_block = Block::default()
        .title(" Saved Request (1) ")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(list_border_color));

    let list = List::new(items)
        .block(list_block)
        .highlight_style(Style::default().fg(Color::Yellow));

    // Render list di area kiri (chunks[0])
    f.render_widget(list, chunks[0]);

    // Panel Kanan: Area Detail/Response (Dummy)
    let detail_text = match &app.status {
        AppStatus::Loading => "MENGIRIM REQUEST... HARAP TUNGGU...".to_string(),
        AppStatus::Error(e) => format!("ERROR:\n{}", e),
        AppStatus::Idle => {
            // Jika ada response, tampilkan. Jika tidak. tampilkan panduan.
            if let Some(res) = &app.active_response {
                format!(
                    "STATUS: {}\nDURASI: {} ms\nBODY: \n{}",
                    res.status, res.duration, res.body
                )
            } else {
                "Pilih request di kiri lalu tekan ENTER untuk mengirim request".to_string()
            }
        }
    };

    let detail_block = Block::default()
        .title(" Details / Response (2) ")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(response_border_color));

    let detail_panel = Paragraph::new(detail_text)
        .block(detail_block)
        .scroll((app.scroll_position, 0));

    // Render detail di area kanan (chunks[1])
    f.render_widget(detail_panel, chunks[1]);
}
