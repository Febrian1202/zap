use crate::core::response::ZapResponse;
use crate::core::storage::{Environment, SavedRequest};
use std::time::Instant;

pub enum AppStatus {
    Idle,
    Loading { started: Instant },
    Error(String),
}

pub enum ActivePanel {
    List,
    Response,
}

pub enum AppMode {
    Normal,
    EnvPopUp,
}

pub struct App {
    pub mode: AppMode,
    pub should_quit: bool,
    pub selected_index: usize,

    // Data dari core
    pub saved_requests: Vec<(String, SavedRequest)>,
    pub active_response: Option<ZapResponse>,
    pub status: AppStatus,
    // Nomor pengiriman terakhir. Hasil dengan nomor lain sudah basi.
    request_id: u64,
    pub active_panel: ActivePanel,
    pub scroll_position: u16,

    pub environments: Vec<Environment>,
    pub selected_env_index: Option<usize>,
    pub popup_scroll_index: usize,
}

impl App {
    pub fn new(
        saved_requests: Vec<(String, SavedRequest)>,
        environments: Vec<Environment>,
    ) -> Self {
        Self {
            mode: AppMode::Normal,
            should_quit: false,
            selected_index: 0,
            saved_requests,
            active_response: None,
            status: AppStatus::Idle,
            request_id: 0,
            active_panel: ActivePanel::List,
            scroll_position: 0,
            environments,
            selected_env_index: None,
            popup_scroll_index: 0,
        }
    }

    // Mulai pengiriman baru. Hasil pengiriman sebelumnya tidak berlaku lagi.
    pub fn begin_request(&mut self) -> u64 {
        self.request_id += 1;
        self.active_response = None;
        self.status = AppStatus::Loading {
            started: Instant::now(),
        };
        self.request_id
    }

    // Tampilkan hasil, kecuali kalau bukan dari pengiriman terakhir.
    pub fn finish_request(&mut self, id: u64, result: Result<ZapResponse, String>) {
        if id != self.request_id {
            return;
        }
        match result {
            Ok(response) => {
                self.active_response = Some(response);
                self.status = AppStatus::Idle;
            }
            Err(message) => self.status = AppStatus::Error(message),
        }
    }

    // Request-nya sendiri tetap berjalan di thread, tapi hasilnya akan diabaikan.
    pub fn stop_waiting(&mut self) {
        if let AppStatus::Loading { .. } = self.status {
            self.request_id += 1;
            self.status = AppStatus::Idle;
        }
    }

    // Function helper untuk popup
    pub fn toggle_env_popup(&mut self) {
        match self.mode {
            AppMode::Normal => self.mode = AppMode::EnvPopUp,
            AppMode::EnvPopUp => self.mode = AppMode::Normal,
        }
    }

    pub fn popup_move_up(&mut self) {
        if self.popup_scroll_index > 0 {
            self.popup_scroll_index -= 1;
        }
    }

    pub fn popup_move_down(&mut self) {
        if self.popup_scroll_index < self.environments.len() {
            self.popup_scroll_index += 1;
        }
    }

    pub fn toggle_focus(&mut self) {
        match self.active_panel {
            ActivePanel::List => self.active_panel = ActivePanel::Response,
            ActivePanel::Response => self.active_panel = ActivePanel::List,
        }
    }

    pub fn focus_list(&mut self) {
        self.active_panel = ActivePanel::List;
    }

    pub fn focus_response(&mut self) {
        self.active_panel = ActivePanel::Response;
    }

    pub fn move_up(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
        }
    }

    pub fn move_down(&mut self) {
        if !self.saved_requests.is_empty() && self.selected_index < self.saved_requests.len() - 1 {
            self.selected_index += 1;
        }
    }

    pub fn scroll_down(&mut self) {
        self.scroll_position += 1;
    }

    pub fn scroll_up(&mut self) {
        if self.scroll_position > 0 {
            self.scroll_position -= 1;
        }
    }

    pub fn reset_scroll(&mut self) {
        self.scroll_position = 0;
    }
}
