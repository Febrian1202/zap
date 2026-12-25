pub mod app;
mod event;

use crate::core::request::ZapRequest;
use crate::core::storage::{Environment, SavedRequest};
use app::{ActivePanel, App, AppMode, AppStatus};
use crossterm::event::{Event, KeyCode};
use event::Message;
use ratatui::{
    DefaultTerminal,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, BorderType, Borders, List, ListItem, Paragraph},
};
use std::io;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::Duration;

/// Jeda gambar ulang selama waktu tunggu request tampil di layar.
const WAITING_TICK: Duration = Duration::from_millis(100);

/// Buka TUI sampai user keluar. Terminal dipulihkan juga saat error dan panic.
pub fn run_app(
    saved_requests: Vec<(String, SavedRequest)>,
    environments: Vec<Environment>,
) -> io::Result<()> {
    let result = ratatui::try_init()
        .and_then(|mut terminal| event_loop(&mut terminal, App::new(saved_requests, environments)));
    let restored = ratatui::try_restore();
    result.and(restored)
}

fn event_loop(terminal: &mut DefaultTerminal, mut app: App) -> io::Result<()> {
    let (tx, rx) = mpsc::channel();
    event::spawn_input_reader(tx.clone());

    while !app.should_quit {
        terminal.draw(|f| draw_ui(f, &mut app))?;

        // Tidur sampai ada kejadian. Hanya waktu tunggu yang perlu bangun berkala.
        let first = if let AppStatus::Loading { .. } = app.status {
            match rx.recv_timeout(WAITING_TICK) {
                Ok(message) => message,
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => break,
            }
        } else {
            match rx.recv() {
                Ok(message) => message,
                Err(_) => break,
            }
        };

        // Habiskan antrean dulu, supaya banyak input sekaligus cukup digambar sekali.
        for message in std::iter::once(first).chain(rx.try_iter()) {
            handle_message(&mut app, message, &tx)?;
        }
    }

    Ok(())
}

fn handle_message(app: &mut App, message: Message, tx: &Sender<Message>) -> io::Result<()> {
    match message {
        Message::Input(Event::Key(key)) if key.is_press() => match app.mode {
            AppMode::Normal => handle_normal_key(app, key.code, tx),
            AppMode::EnvPopUp => handle_popup_key(app, key.code),
        },
        // Input lain, misalnya perubahan ukuran terminal, cukup memicu gambar ulang.
        Message::Input(_) => {}
        Message::InputFailed(err) => return Err(err),
        Message::Response { id, result } => app.finish_request(id, result),
        Message::WorkerPanicked => {
            return Err(io::Error::other("Zap berhenti karena kesalahan internal"));
        }
    }
    Ok(())
}

fn handle_normal_key(app: &mut App, key: KeyCode, tx: &Sender<Message>) {
    match key {
        KeyCode::Char('q') => app.should_quit = true,

        // Navigasi Panel
        KeyCode::Tab | KeyCode::Left | KeyCode::Right => app.toggle_focus(),
        KeyCode::Char('1') => app.focus_list(),
        KeyCode::Char('2') => app.focus_response(),

        // Navigasi Scroll
        KeyCode::Char('k') => match app.active_panel {
            ActivePanel::List => app.move_up(),
            ActivePanel::Response => app.scroll_up(),
        },
        KeyCode::Char('j') => match app.active_panel {
            ActivePanel::List => app.move_down(),
            ActivePanel::Response => app.scroll_down(),
        },

        // ENTER hanya berfungsi pada panel list
        KeyCode::Enter => {
            if let ActivePanel::List = app.active_panel {
                send_selected(app, tx);
            }
        }
        KeyCode::Esc => app.stop_waiting(),
        KeyCode::Char('e') => app.toggle_env_popup(),
        _ => {}
    }
}

fn handle_popup_key(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Char('q') | KeyCode::Esc | KeyCode::Char('e') => app.toggle_env_popup(),
        KeyCode::Up | KeyCode::Char('k') => app.popup_move_up(),
        KeyCode::Down | KeyCode::Char('j') => app.popup_move_down(),
        KeyCode::Enter => {
            // Baris pertama adalah "None"
            app.selected_env_index = app.popup_scroll_index.checked_sub(1);
            app.toggle_env_popup();
        }
        _ => {}
    }
}

fn send_selected(app: &mut App, tx: &Sender<Message>) {
    app.reset_scroll();
    let Some((_, saved)) = app.saved_requests.get(app.selected_index) else {
        return;
    };

    let request = ZapRequest::try_from(saved);
    let id = app.begin_request();
    match request {
        Ok(request) => {
            let environment = app
                .selected_env_index
                .and_then(|idx| app.environments.get(idx))
                .cloned();
            event::spawn_request(tx.clone(), id, request, environment);
        }
        Err(e) => app.finish_request(id, Err(e.to_string())),
    }
}

fn draw_ui(f: &mut ratatui::Frame, app: &mut App) {
    // Tampilkan nama env yang aktif di title blok list
    let env_name = match app.selected_env_index {
        Some(idx) => app.environments[idx].name.clone(),
        None => "None".to_string(),
    };
    let list_title = format!(" Saved Request (1) | Env: [{}] (tekan 'e') ", env_name);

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
        .title(list_title)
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
        AppStatus::Loading { started } => format!(
            "MENGIRIM REQUEST... {:.1} dtk (Esc: berhenti menunggu)",
            started.elapsed().as_secs_f32()
        ),
        AppStatus::Error(e) => format!("ERROR:\n{}", e),
        AppStatus::Idle => {
            // Jika ada response, tampilkan. Jika tidak. tampilkan panduan.
            if let Some(res) = &app.active_response {
                format!(
                    "STATUS: {}\nDURASI: {} ms\nBODY: \n{}",
                    res.status,
                    res.duration.as_millis(),
                    res.body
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

    // Render Popup
    if let AppMode::EnvPopUp = app.mode {
        // Buat area kotak di tengah layar menggunakan fungsi helper
        let popup_area = centered_rect(60, 40, f.area());

        // Susun isi list environment di popup
        let mut env_items = vec![ListItem::new(if app.popup_scroll_index == 0 {
            ">> None"
        } else {
            "   None"
        })];

        for (i, env) in app.environments.iter().enumerate() {
            let text = if app.popup_scroll_index == i + 1 {
                format!(">> {}", env.name)
            } else {
                format!("   {}", env.name)
            };
            env_items.push(ListItem::new(text))
        }

        let popup_list = List::new(env_items).block(
            Block::default()
                .title(" Select Environment ")
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(Color::Cyan)),
        );

        // Kosongkan latar belakang popup (Clear)
        f.render_widget(ratatui::widgets::Clear, popup_area);
        // Render list environment di popup
        f.render_widget(popup_list, popup_area);
    }
}

// Helper function
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    // Potong secara vertikal
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    // Hasil gabungan tengah vertikal
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
