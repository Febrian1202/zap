pub mod app;
mod event;
mod view;

use crate::core::request::ZapRequest;
use crate::core::storage::{Environment, SavedRequest};
use app::{App, AppMode, AppStatus, Focus};
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use event::Message;
use ratatui::DefaultTerminal;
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
        terminal.draw(|f| view::draw(f, &mut app))?;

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
        Message::Input(Event::Key(key)) if key.is_press() => handle_key(app, key, tx),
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

fn handle_key(app: &mut App, key: KeyEvent, tx: &Sender<Message>) {
    // Kombinasi Ctrl ditangani terpisah, supaya Ctrl+K tidak terbaca sebagai `k`.
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        match (key.code, app.mode) {
            (KeyCode::Char('c'), _) => app.should_quit = true,
            (KeyCode::Char('j'), AppMode::Normal) => send_opened(app, tx),
            (KeyCode::Char('e'), AppMode::Normal) => app.open_env_popup(),
            _ => {}
        }
        return;
    }

    match app.mode {
        AppMode::Normal => handle_normal_key(app, key.code, tx),
        AppMode::EnvPopUp => handle_popup_key(app, key.code),
    }
}

fn handle_normal_key(app: &mut App, key: KeyCode, tx: &Sender<Message>) {
    match key {
        KeyCode::Tab => app.focus_next(),
        KeyCode::BackTab => app.focus_previous(),
        KeyCode::Up | KeyCode::Char('k') => app.move_up(),
        KeyCode::Down | KeyCode::Char('j') => app.move_down(),
        KeyCode::Left | KeyCode::Char('h') => app.tab_left(),
        KeyCode::Right | KeyCode::Char('l') => app.tab_right(),
        KeyCode::Enter => match app.focus {
            Focus::UrlBar => send_opened(app, tx),
            Focus::Collection => app.open_selected(),
            Focus::Request | Focus::Response => {}
        },
        KeyCode::Esc => app.stop_waiting(),
        _ => {}
    }
}

fn handle_popup_key(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Esc => app.close_env_popup(),
        KeyCode::Up | KeyCode::Char('k') => app.popup_move_up(),
        KeyCode::Down | KeyCode::Char('j') => app.popup_move_down(),
        KeyCode::Enter => app.apply_popup_choice(),
        _ => {}
    }
}

fn send_opened(app: &mut App, tx: &Sender<Message>) {
    app.reset_scroll();
    let Some(opened) = &app.opened else {
        app.status = AppStatus::Error {
            message: "Belum ada request yang dibuka. Pilih di Collection, lalu tekan Enter."
                .to_string(),
            hint: None,
        };
        return;
    };

    let request = ZapRequest::try_from(&opened.request);
    let id = app.begin_request();
    match request {
        Ok(request) => {
            let environment = app.active_environment().cloned();
            event::spawn_request(tx.clone(), id, request, environment);
        }
        Err(e) => app.finish_request(id, Err(e)),
    }
}
