use crate::core::error::ZapError;
use crate::core::request::HttpMethod;
use crate::core::response::ZapResponse;
use crate::core::storage::{Environment, SavedRequest, Storage};
use crate::ui::input::TextInput;
use crate::ui::wrap::WrappedRows;
use ratatui::widgets::ListState;
use std::collections::BTreeMap;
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

#[derive(Debug)]
pub enum AppMode {
    Normal,
    EnvPopUp,
    MethodPopUp,
    /// Meminta nama untuk request yang belum pernah disimpan.
    NamePopUp {
        input: TextInput,
        error: Option<String>,
        next: Option<NextStep>,
    },
    /// Menanyakan nasib editan sebelum `next` dijalankan.
    UnsavedPopUp {
        next: NextStep,
    },
    SaveFailedPopUp {
        message: String,
    },
}

/// Aksi yang membuang isi layar, jadi harus menunggu editan disimpan atau dibuang.
#[derive(Debug, Clone)]
pub enum NextStep {
    // Nama, bukan indeks, karena menyimpan bisa menggeser urutan koleksi.
    Open(String),
    New,
    Quit,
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

/// Request yang sedang tampil di layar, terpisah dari koleksi.
#[derive(Debug)]
pub struct Draft {
    // `None` berarti belum pernah disimpan.
    pub name: Option<String>,
    // Tetap teks, karena file koleksi bisa berisi method yang tidak dikenal.
    pub method: String,
    pub url: TextInput,
    pub headers: Vec<String>,
    pub body: Option<String>,
    // Isi saat dibuka atau terakhir disimpan, untuk mengenali editan.
    original: SavedRequest,
}

impl Draft {
    fn empty() -> Self {
        Self::new(
            None,
            SavedRequest {
                method: HttpMethod::Get.as_str().to_string(),
                url: String::new(),
                headers: Vec::new(),
                body: None,
            },
        )
    }

    fn new(name: Option<String>, saved: SavedRequest) -> Self {
        Self {
            name,
            method: saved.method.clone(),
            url: TextInput::new(&saved.url),
            headers: saved.headers.clone(),
            body: saved.body.clone(),
            original: saved,
        }
    }

    /// Isi layar berbeda dari yang tersimpan. Dipanggil setiap gambar ulang, jadi
    /// dibandingkan per bagian tanpa menyalin body.
    pub fn is_modified(&self) -> bool {
        self.method != self.original.method
            || self.url.text() != self.original.url
            || self.headers != self.original.headers
            || self.body != self.original.body
    }

    /// Isi layar dalam bentuk yang bisa dikirim atau disimpan.
    pub fn to_saved(&self) -> SavedRequest {
        SavedRequest {
            method: self.method.clone(),
            url: self.url.text().to_string(),
            headers: self.headers.clone(),
            body: self.body.clone(),
        }
    }
}

#[derive(Debug)]
pub struct App {
    pub mode: AppMode,
    // Pesan singkat di status bar, sampai tombol berikutnya ditekan.
    pub notice: Option<String>,
    pub should_quit: bool,
    pub focus: Focus,
    pub selected_index: usize,
    // Menyimpan posisi gulir Collection di antara dua gambar ulang.
    pub collection_state: ListState,
    pub draft: Draft,
    pub request_tab: RequestTab,
    pub response_tab: ResponseTab,

    // Data dari core
    storage: Storage,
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
    pub popup_index: usize,
}

impl App {
    pub fn new(
        storage: Storage,
        saved_requests: Vec<(String, SavedRequest)>,
        environments: Vec<Environment>,
    ) -> Self {
        Self {
            mode: AppMode::Normal,
            notice: None,
            should_quit: false,
            focus: Focus::UrlBar,
            selected_index: 0,
            collection_state: ListState::default(),
            draft: Draft::empty(),
            request_tab: RequestTab::Body,
            response_tab: ResponseTab::Body,
            storage,
            saved_requests,
            active_response: None,
            status: AppStatus::Idle,
            request_id: 0,
            response_rows: None,
            scroll_position: 0,
            max_scroll: 0,
            environments,
            selected_env_index: None,
            popup_index: 0,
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

    pub fn open_env_popup(&mut self) {
        // Baris pertama popup adalah "None".
        self.popup_index = self.selected_env_index.map_or(0, |idx| idx + 1);
        self.mode = AppMode::EnvPopUp;
    }

    pub fn open_method_popup(&mut self) {
        self.popup_index = HttpMethod::ALL
            .iter()
            .position(|method| method.as_str().eq_ignore_ascii_case(&self.draft.method))
            .unwrap_or(0);
        self.mode = AppMode::MethodPopUp;
    }

    pub fn close_popup(&mut self) {
        self.mode = AppMode::Normal;
    }

    pub fn apply_popup_choice(&mut self) {
        match self.mode {
            AppMode::EnvPopUp => self.selected_env_index = self.popup_index.checked_sub(1),
            AppMode::MethodPopUp => {
                if let Some(method) = HttpMethod::ALL.get(self.popup_index) {
                    self.draft.method = method.as_str().to_string();
                }
            }
            _ => {}
        }
        self.close_popup();
    }

    pub fn popup_move_up(&mut self) {
        self.popup_index = self.popup_index.saturating_sub(1);
    }

    pub fn popup_move_down(&mut self) {
        let last = match self.mode {
            AppMode::MethodPopUp => HttpMethod::ALL.len() - 1,
            _ => self.environments.len(),
        };
        self.popup_index = (self.popup_index + 1).min(last);
    }

    pub fn focus_next(&mut self) {
        self.focus = self.focus.next();
    }

    pub fn focus_previous(&mut self) {
        self.focus = self.focus.previous();
    }

    pub fn open_selected(&mut self) {
        if let Some((name, _)) = self.saved_requests.get(self.selected_index) {
            self.request_step(NextStep::Open(name.clone()));
        }
    }

    /// Jalankan `next`, atau tanyakan dulu kalau ada editan yang akan hilang.
    pub fn request_step(&mut self, next: NextStep) {
        if self.draft.is_modified() {
            self.mode = AppMode::UnsavedPopUp { next };
        } else {
            self.run_step(next);
        }
    }

    /// Jalankan `next` tanpa bertanya. Editan di layar dibuang.
    pub fn run_step(&mut self, next: NextStep) {
        self.mode = AppMode::Normal;
        match next {
            NextStep::Open(name) => {
                let position = self.position_of(&name);
                if let Some(index) = position
                    && let Some((_, saved)) = self.saved_requests.get(index)
                {
                    self.draft = Draft::new(Some(name), saved.clone());
                    self.selected_index = index;
                }
            }
            NextStep::New => {
                self.draft = Draft::empty();
                self.focus = Focus::UrlBar;
            }
            NextStep::Quit => self.should_quit = true,
        }
    }

    /// Simpan isi layar, lalu jalankan `next`. Request tanpa nama meminta nama dulu.
    pub fn save(&mut self, next: Option<NextStep>) {
        let Some(name) = self.draft.name.clone() else {
            self.mode = AppMode::NamePopUp {
                input: TextInput::default(),
                error: None,
                next,
            };
            return;
        };
        if !self.draft.is_modified() {
            self.notice = Some("Tidak ada perubahan".to_string());
            return;
        }

        let saved = self.draft.to_saved();
        match self.storage.update_request(&name, &saved) {
            Ok(collection) => self.finish_save(name, saved, collection, next),
            Err(e) => self.fail_save(&e),
        }
    }

    /// Simpan request baru dengan nama dari popup.
    pub fn submit_name(&mut self) {
        let AppMode::NamePopUp { input, error, next } = &mut self.mode else {
            return;
        };
        let name = input.text().trim().to_string();
        let saved = self.draft.to_saved();
        match self.storage.add_request(&name, &saved) {
            Ok(collection) => {
                let next = next.take();
                self.finish_save(name, saved, collection, next);
            }
            Err(e @ (ZapError::EmptyName | ZapError::NameTaken)) => *error = Some(e.to_string()),
            Err(e) => self.fail_save(&e),
        }
    }

    fn finish_save(
        &mut self,
        name: String,
        saved: SavedRequest,
        collection: BTreeMap<String, SavedRequest>,
        next: Option<NextStep>,
    ) {
        self.saved_requests = collection.into_iter().collect();
        self.selected_index = self.position_of(&name).unwrap_or(0);
        self.notice = Some(format!("Tersimpan: {name}"));
        self.draft.name = Some(name);
        self.draft.original = saved;
        self.mode = AppMode::Normal;
        if let Some(next) = next {
            self.run_step(next);
        }
    }

    // Editan tetap di layar, dan aksi yang menunggu sengaja tidak dilanjutkan.
    fn fail_save(&mut self, error: &ZapError) {
        self.mode = AppMode::SaveFailedPopUp {
            message: error.to_string(),
        };
    }

    fn position_of(&self, name: &str) -> Option<usize> {
        self.saved_requests.iter().position(|(n, _)| n == name)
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
