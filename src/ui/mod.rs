pub mod app;
mod auth;
mod body;
mod event;
mod input;
mod pairs;
mod view;
mod wrap;

use crate::core::request::ZapRequest;
use crate::core::storage::{Environment, SavedRequest, Storage};
use app::{App, AppMode, AppStatus, Focus, NextStep, RequestTab, ScreenSize};
use body::BodyEditor;
use crossterm::event::{
    DisableBracketedPaste, EnableBracketedPaste, Event, KeyCode, KeyEvent, KeyModifiers,
};
use crossterm::execute;
use event::Message;
use input::TextInput;
use ratatui::DefaultTerminal;
use ratatui_textarea::CursorMove;
use std::io;
use std::panic;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::Duration;

/// Jeda gambar ulang selama waktu tunggu request tampil di layar.
const WAITING_TICK: Duration = Duration::from_millis(100);

/// Buka TUI sampai user keluar. Terminal dipulihkan juga saat error dan panic.
pub fn run_app(
    storage: Storage,
    saved_requests: Vec<(String, SavedRequest)>,
    environments: Vec<Environment>,
) -> io::Result<()> {
    // Dipasang sebelum hook Ratatui, supaya keduanya jalan saat panic.
    let default_hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        disable_paste_mode();
        default_hook(info);
    }));

    let result = ratatui::try_init().and_then(|mut terminal| {
        // Tanpa mode ini, baris baru di teks tempelan terbaca sebagai tombol kirim.
        // Terminal yang tidak mendukungnya tetap bisa dipakai.
        let _ = execute!(io::stdout(), EnableBracketedPaste);
        event_loop(
            &mut terminal,
            App::new(storage, saved_requests, environments),
        )
    });
    disable_paste_mode();
    let restored = ratatui::try_restore();
    result.and(restored)
}

fn disable_paste_mode() {
    let _ = execute!(io::stdout(), DisableBracketedPaste);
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
        // Isian tidak terlihat, jadi tempelan bisa masuk ke tempat yang salah.
        Message::Input(Event::Paste(_)) if app.screen == ScreenSize::TooSmall => {}
        Message::Input(Event::Paste(text)) => match &mut app.mode {
            AppMode::Normal if app.focus == Focus::UrlBar => app.draft.url.paste(&text),
            AppMode::Normal if app.focus == Focus::RequestContent => {
                if app.request_tab == RequestTab::Body {
                    app.draft.body.paste(&text);
                } else if let Some(table) = app.draft.table_mut(app.request_tab) {
                    table.edit(|cell| cell.paste(&text));
                } else if let Some(input) = app.draft.auth.active_field() {
                    input.paste(&text);
                }
            }
            AppMode::NamePopUp { input, .. } => input.paste(&text),
            _ => {}
        },
        // Input lain, misalnya perubahan ukuran terminal, cukup memicu gambar ulang.
        Message::Input(_) => {}
        Message::InputFailed(err) => return Err(err),
        Message::Response { id, result } => app.finish_request(id, result),
        Message::Copied { tab, result } => app.finish_copy(tab, result),
        Message::WorkerPanicked => {
            return Err(io::Error::other("Zap berhenti karena kesalahan internal"));
        }
    }
    Ok(())
}

fn handle_key(app: &mut App, key: KeyEvent, tx: &Sender<Message>) {
    // Panel dan popup tidak terlihat, jadi hanya tombol keluar yang aman diterima.
    let is_quit = key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c');
    if app.screen == ScreenSize::TooSmall && !is_quit {
        return;
    }
    app.notice = None;

    // Kombinasi Ctrl ditangani terpisah, supaya Ctrl+K tidak terbaca sebagai `k`.
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        match (key.code, &app.mode) {
            (KeyCode::Char('c'), _) => app.request_step(NextStep::Quit),
            (KeyCode::Char('j'), AppMode::Normal) => send_draft(app, tx),
            (KeyCode::Char('s'), AppMode::Normal) => app.save(None),
            (KeyCode::Char('n'), AppMode::Normal) => app.request_step(NextStep::New),
            (KeyCode::Char('e'), AppMode::Normal) => app.open_env_popup(),
            (KeyCode::Char('t'), AppMode::Normal) => app.open_method_popup(),
            (KeyCode::Char('d'), AppMode::Normal) if app.focus == Focus::RequestContent => {
                if let Some(table) = app.draft.table_mut(app.request_tab) {
                    table.delete_row();
                }
            }
            _ => {}
        }
        return;
    }

    match (&mut app.mode, key.code) {
        (AppMode::Normal, code) => handle_normal_key(app, code, tx),
        (_, KeyCode::Esc) => app.close_popup(),
        (AppMode::EnvPopUp | AppMode::MethodPopUp, code) => handle_list_popup_key(app, code),
        (AppMode::NamePopUp { .. }, KeyCode::Enter) => app.submit_name(),
        (AppMode::NamePopUp { input, error, .. }, code) => {
            *error = None;
            edit_text(input, code);
        }
        (AppMode::UnsavedPopUp { next }, code) => {
            let next = next.clone();
            match code {
                KeyCode::Char('s') => app.save(Some(next)),
                KeyCode::Char('b') => app.run_step(next),
                _ => {}
            }
        }
        // Enter sengaja tidak menghapus, supaya tidak terpencet.
        (AppMode::DeletePopUp { .. }, KeyCode::Char('y')) => app.confirm_delete(),
        (AppMode::DeletePopUp { .. } | AppMode::SaveFailedPopUp { .. }, _) => {}
    }
}

fn handle_normal_key(app: &mut App, key: KeyCode, tx: &Sender<Message>) {
    match key {
        KeyCode::Tab => app.focus_next(),
        KeyCode::BackTab => app.focus_previous(),
        KeyCode::Esc => app.stop_waiting(),
        KeyCode::Enter if app.focus == Focus::UrlBar => send_draft(app, tx),
        // Di URL bar semua huruf adalah isian, bukan tombol pintas.
        _ if app.focus == Focus::UrlBar => edit_text(&mut app.draft.url, key),
        _ if app.focus == Focus::RequestContent => match app.request_tab {
            RequestTab::Body => edit_body(&mut app.draft.body, key),
            RequestTab::Headers | RequestTab::Query => handle_table_key(app, key),
            RequestTab::Auth => handle_auth_key(app, key),
        },
        KeyCode::Enter | KeyCode::Down | KeyCode::Char('j') if app.focus == Focus::Request => {
            app.enter_content();
        }
        KeyCode::Up | KeyCode::Char('k') => app.move_up(),
        KeyCode::Down | KeyCode::Char('j') => app.move_down(),
        KeyCode::Left | KeyCode::Char('h') => app.tab_left(),
        KeyCode::Right | KeyCode::Char('l') => app.tab_right(),
        KeyCode::Enter if app.focus == Focus::Collection => app.open_selected(),
        KeyCode::Char('d') if app.focus == Focus::Collection => app.open_delete_popup(),
        KeyCode::Char('r') if app.focus == Focus::Collection => app.open_rename_popup(),
        KeyCode::Char('y') => {
            if let Some((tab, text)) = app.text_to_copy() {
                event::spawn_copy(tx.clone(), tab, text);
            }
        }
        _ => {}
    }
}

// Di dalam tabel semua huruf adalah isian, sama seperti di URL bar.
fn handle_table_key(app: &mut App, key: KeyCode) {
    let Some(table) = app.draft.table_mut(app.request_tab) else {
        return;
    };
    match key {
        KeyCode::Enter => table.enter(),
        KeyCode::Up => {
            if !table.up() {
                app.focus = Focus::Request;
            }
        }
        KeyCode::Down => table.down(),
        KeyCode::Left => table.left(),
        KeyCode::Right => table.right(),
        _ => table.edit(|cell| edit_text(cell, key)),
    }
}

fn handle_auth_key(app: &mut App, key: KeyCode) {
    let auth = &mut app.draft.auth;
    match key {
        KeyCode::Enter | KeyCode::Down => auth.down(),
        KeyCode::Up => {
            if !auth.up() {
                app.focus = Focus::Request;
            }
        }
        _ => {
            if let Some(input) = auth.active_field() {
                edit_text(input, key);
                return;
            }
            match key {
                KeyCode::Left | KeyCode::Char('h') => auth.previous_kind(),
                KeyCode::Right | KeyCode::Char('l') => auth.next_kind(),
                KeyCode::Char('j') => auth.down(),
                KeyCode::Char('k') => app.focus = Focus::Request,
                _ => {}
            }
        }
    }
}

fn edit_body(body: &mut BodyEditor, key: KeyCode) {
    match key {
        KeyCode::Char(character) => body.edit(|area| area.insert_char(character)),
        KeyCode::Enter => body.edit(|area| area.insert_newline()),
        KeyCode::Backspace => body.edit(|area| {
            area.delete_char();
        }),
        KeyCode::Delete => body.edit(|area| {
            area.delete_next_char();
        }),
        KeyCode::Up => body.move_cursor(CursorMove::Up),
        KeyCode::Down => body.move_cursor(CursorMove::Down),
        KeyCode::Left => body.move_cursor(CursorMove::Back),
        KeyCode::Right => body.move_cursor(CursorMove::Forward),
        KeyCode::Home => body.move_cursor(CursorMove::Head),
        KeyCode::End => body.move_cursor(CursorMove::End),
        _ => {}
    }
}

fn edit_text(input: &mut TextInput, key: KeyCode) {
    match key {
        KeyCode::Char(character) => input.insert(character),
        KeyCode::Backspace => input.backspace(),
        KeyCode::Delete => input.delete(),
        KeyCode::Left => input.left(),
        KeyCode::Right => input.right(),
        KeyCode::Home => input.home(),
        KeyCode::End => input.end(),
        _ => {}
    }
}

fn handle_list_popup_key(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Up | KeyCode::Char('k') => app.popup_move_up(),
        KeyCode::Down | KeyCode::Char('j') => app.popup_move_down(),
        KeyCode::Enter => app.apply_popup_choice(),
        _ => {}
    }
}

fn send_draft(app: &mut App, tx: &Sender<Message>) {
    let request = ZapRequest::try_from(&app.draft.to_saved());
    let id = app.begin_request();
    match request {
        Ok(request) => {
            let environment = app.active_environment().cloned();
            event::spawn_request(tx.clone(), id, request, environment);
        }
        Err(e) => app.finish_request(id, Err(e)),
    }
}
