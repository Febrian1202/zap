use crate::core::error::ZapError;
use crate::core::response::ZapResponse;
use crate::core::storage::{Environment, SavedRequest};
use crate::ui::wrap::WrappedRows;
use ratatui::widgets::ListState;
use std::time::Instant;

const ENVIRONMENT_HINT: &str = "Ganti environment dengan ^E.";

#[derive(Debug)]
pub enum AppStatus {
    Idle,
    Loading {
        started: Instant,
    },
    Error {
        message: String,
        hint: Option<&'static str>,
    },
}

#[derive(Debug, Clone, Copy)]
pub enum AppMode {
    Normal,
    EnvPopUp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    UrlBar,
    Collection,
    Request,
    Response,
}

impl Focus {
    fn next(self) -> Self {
        match self {
            Self::UrlBar => Self::Collection,
            Self::Collection => Self::Request,
            Self::Request => Self::Response,
            Self::Response => Self::UrlBar,
        }
    }

    fn previous(self) -> Self {
        match self {
            Self::UrlBar => Self::Response,
            Self::Collection => Self::UrlBar,
            Self::Request => Self::Collection,
            Self::Response => Self::Request,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestTab {
    Headers,
    Body,
    Query,
    Auth,
}

impl RequestTab {
    /// Semua tab, sesuai urutan tampilnya.
    pub const ALL: [Self; 4] = [Self::Headers, Self::Body, Self::Query, Self::Auth];

    pub fn label(self) -> &'static str {
        match self {
            Self::Headers => "Headers",
            Self::Body => "Body",
            Self::Query => "Query",
            Self::Auth => "Auth",
        }
    }

    fn left(self) -> Self {
        match self {
            Self::Headers | Self::Body => Self::Headers,
            Self::Query => Self::Body,
            Self::Auth => Self::Query,
        }
    }

    fn right(self) -> Self {
        match self {
            Self::Headers => Self::Body,
            Self::Body => Self::Query,
            Self::Query | Self::Auth => Self::Auth,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResponseTab {
    Body,
    Headers,
}

impl ResponseTab {
    /// Semua tab, sesuai urutan tampilnya.
    pub const ALL: [Self; 2] = [Self::Body, Self::Headers];

    pub fn label(self) -> &'static str {
        match self {
            Self::Body => "Body",
            Self::Headers => "Headers",
        }
    }
}

/// Salinan kerja dari request yang sedang dibuka, terpisah dari koleksi.
#[derive(Debug)]
pub struct OpenedRequest {
    pub name: String,
    pub request: SavedRequest,
}

#[derive(Debug)]
pub struct App {
    pub mode: AppMode,
    pub should_quit: bool,
    pub focus: Focus,
    pub selected_index: usize,
    // Menyimpan posisi gulir Collection di antara dua gambar ulang.
    pub collection_state: ListState,
    pub opened: Option<OpenedRequest>,
    pub request_tab: RequestTab,
    pub response_tab: ResponseTab,

    // Data dari core
    pub saved_requests: Vec<(String, SavedRequest)>,
    pub active_response: Option<ZapResponse>,
    pub status: AppStatus,
    // Nomor pengiriman terakhir. Hasil dengan nomor lain sudah basi.
    request_id: u64,
    // Hasil pembungkusan body, dihitung ulang saat response atau lebar panel berubah.
    pub response_rows: Option<WrappedRows>,
    pub scroll_position: usize,
    // Batas gulir menurut gambar terakhir, karena tergantung ukuran panel.
    pub max_scroll: usize,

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
            focus: Focus::UrlBar,
            selected_index: 0,
            collection_state: ListState::default(),
            opened: None,
            request_tab: RequestTab::Body,
            response_tab: ResponseTab::Body,
            saved_requests,
            active_response: None,
            status: AppStatus::Idle,
            request_id: 0,
            response_rows: None,
            scroll_position: 0,
            max_scroll: 0,
            environments,
            selected_env_index: None,
            popup_scroll_index: 0,
        }
    }

    pub fn active_environment(&self) -> Option<&Environment> {
        self.selected_env_index
            .and_then(|idx| self.environments.get(idx))
    }

    // Mulai pengiriman baru. Hasil pengiriman sebelumnya tidak berlaku lagi.
    pub fn begin_request(&mut self) -> u64 {
        self.request_id += 1;
        self.active_response = None;
        self.response_rows = None;
        self.scroll_position = 0;
        self.status = AppStatus::Loading {
            started: Instant::now(),
        };
        self.request_id
    }

    // Tampilkan hasil, kecuali kalau bukan dari pengiriman terakhir.
    pub fn finish_request(&mut self, id: u64, result: Result<ZapResponse, ZapError>) {
        if id != self.request_id {
            return;
        }
        match result {
            Ok(response) => {
                self.active_response = Some(response);
                self.status = AppStatus::Idle;
            }
            Err(error) => {
                let hint = match error {
                    ZapError::UnknownVariable { .. } | ZapError::EnvironmentNotSelected(_) => {
                        Some(ENVIRONMENT_HINT)
                    }
                    _ => None,
                };
                self.status = AppStatus::Error {
                    message: error.to_string(),
                    hint,
                };
            }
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
    pub fn open_env_popup(&mut self) {
        // Baris pertama popup adalah "None".
        self.popup_scroll_index = self.selected_env_index.map_or(0, |idx| idx + 1);
        self.mode = AppMode::EnvPopUp;
    }

    pub fn close_env_popup(&mut self) {
        self.mode = AppMode::Normal;
    }

    pub fn apply_popup_choice(&mut self) {
        self.selected_env_index = self.popup_scroll_index.checked_sub(1);
        self.close_env_popup();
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

    pub fn focus_next(&mut self) {
        self.focus = self.focus.next();
    }

    pub fn focus_previous(&mut self) {
        self.focus = self.focus.previous();
    }

    pub fn open_selected(&mut self) {
        if let Some((name, request)) = self.saved_requests.get(self.selected_index) {
            self.opened = Some(OpenedRequest {
                name: name.clone(),
                request: request.clone(),
            });
        }
    }

    pub fn move_up(&mut self) {
        match self.focus {
            Focus::Collection => self.selected_index = self.selected_index.saturating_sub(1),
            Focus::Response if self.response_scrollable() => {
                self.scroll_position = self.scroll_position.saturating_sub(1);
            }
            _ => {}
        }
    }

    pub fn move_down(&mut self) {
        match self.focus {
            Focus::Collection => {
                if self.selected_index + 1 < self.saved_requests.len() {
                    self.selected_index += 1;
                }
            }
            Focus::Response if self.response_scrollable() => {
                self.scroll_position = (self.scroll_position + 1).min(self.max_scroll);
            }
            _ => {}
        }
    }

    /// Panel Response sedang menampilkan isi yang bisa digulir.
    pub fn response_scrollable(&self) -> bool {
        matches!(self.status, AppStatus::Idle)
            && self.active_response.is_some()
            && self.response_tab == ResponseTab::Body
    }

    pub fn tab_left(&mut self) {
        match self.focus {
            Focus::Request => self.request_tab = self.request_tab.left(),
            // Baris tab Response baru ada setelah ada response.
            Focus::Response if self.active_response.is_some() => {
                self.response_tab = ResponseTab::Body;
            }
            _ => {}
        }
    }

    pub fn tab_right(&mut self) {
        match self.focus {
            Focus::Request => self.request_tab = self.request_tab.right(),
            Focus::Response if self.active_response.is_some() => {
                self.response_tab = ResponseTab::Headers;
            }
            _ => {}
        }
    }
}
