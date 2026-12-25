use crate::core::clipboard;
use crate::core::error::ZapError;
use crate::core::request::ZapRequest;
use crate::core::response::ZapResponse;
use crate::core::storage::Environment;
use crate::ui::app::ResponseTab;
use crossterm::event::{self, Event};
use std::io;
use std::panic::{self, AssertUnwindSafe};
use std::sync::mpsc::Sender;
use std::thread;

/// Kejadian yang membangunkan event loop.
#[derive(Debug)]
pub enum Message {
    Input(Event),
    InputFailed(io::Error),
    Response {
        id: u64,
        result: Result<ZapResponse, ZapError>,
    },
    Copied {
        tab: ResponseTab,
        result: Result<(), ZapError>,
    },
    WorkerPanicked,
}

/// Teruskan setiap input terminal ke event loop.
pub fn spawn_input_reader(tx: Sender<Message>) {
    spawn_worker(tx, |tx| {
        loop {
            let (message, failed) = match event::read() {
                Ok(event) => (Message::Input(event), false),
                Err(err) => (Message::InputFailed(err), true),
            };
            if tx.send(message).is_err() || failed {
                break;
            }
        }
    });
}

/// Kirim request di thread lain, supaya layar tetap menerima tombol.
pub fn spawn_request(
    tx: Sender<Message>,
    id: u64,
    request: ZapRequest,
    environment: Option<Environment>,
) {
    spawn_worker(tx, move |tx| {
        let result = request.send(environment.as_ref());
        let _ = tx.send(Message::Response { id, result });
    });
}

/// Salin di thread lain, karena alat clipboard bisa lambat atau macet.
pub fn spawn_copy(tx: Sender<Message>, tab: ResponseTab, text: String) {
    spawn_worker(tx, move |tx| {
        let result = clipboard::copy(&text);
        let _ = tx.send(Message::Copied { tab, result });
    });
}

// Panic hook Ratatui menutup layar TUI walaupun yang panic hanya thread ini.
// Event loop harus ikut berhenti, supaya tidak menggambar di terminal biasa.
fn spawn_worker(tx: Sender<Message>, work: impl FnOnce(&Sender<Message>) + Send + 'static) {
    thread::spawn(move || {
        if panic::catch_unwind(AssertUnwindSafe(|| work(&tx))).is_err() {
            let _ = tx.send(Message::WorkerPanicked);
        }
    });
}
