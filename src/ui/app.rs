use crate::core::error::ZapError;
use crate::core::json::is_json_type;
use crate::core::request::{HttpMethod, is_authorization, split_header};
use crate::core::response::ZapResponse;
use crate::core::storage::{Environment, QueryParam, SavedRequest, Storage};
use crate::ui::auth::{AuthEditor, AuthKind};
use crate::ui::body::BodyEditor;
use crate::ui::input::TextInput;
use crate::ui::pairs::{PairEditor, is_blank};
use crate::ui::wrap::WrappedRows;
use ratatui::widgets::ListState;
use std::borrow::Cow;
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
    NamePopUp {
        input: TextInput,
        error: Option<String>,
        purpose: NamePurpose,
    },
    /// Meminta konfirmasi sebelum menghapus request bernama ini.
    DeletePopUp {
        name: String,
    },
    /// Menanyakan nasib editan sebelum `next` dijalankan.
    UnsavedPopUp {
        next: NextStep,
    },
    SaveFailedPopUp {
        message: String,
    },
}

/// Untuk apa nama di popup dipakai.
#[derive(Debug, Clone)]
pub enum NamePurpose {
    /// Menyimpan request yang belum pernah disimpan, lalu menjalankan `next`.
    Save {
        next: Option<NextStep>,
    },
    Rename {
        old: String,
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

/// Tata letak yang muat di ukuran terminal saat ini.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenSize {
    /// Semua panel tampil.
    Full,
    /// Hanya satu panel yang tampil, mengikuti fokus.
    Compact,
    TooSmall,
}

impl ScreenSize {
    pub const MIN_WIDTH: u16 = 60;
    pub const MIN_HEIGHT: u16 = 15;

    pub fn of(width: u16, height: u16) -> Self {
        if width < Self::MIN_WIDTH || height < Self::MIN_HEIGHT {
            Self::TooSmall
        } else if width < 80 || height < 24 {
            Self::Compact
        } else {
            Self::Full
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    UrlBar,
    Collection,
    /// Baris tab di panel Request.
    Request,
    /// Isi tab di panel Request.
    RequestContent,
    Response,
}

impl Focus {
    fn next(self) -> Self {
        match self {
            Self::UrlBar => Self::Collection,
            Self::Collection => Self::Request,
            Self::Request => Self::RequestContent,
            Self::RequestContent => Self::Response,
            Self::Response => Self::UrlBar,
        }
    }

    fn previous(self) -> Self {
        match self {
            Self::UrlBar => Self::Response,
            Self::Collection => Self::UrlBar,
            Self::Request => Self::Collection,
            Self::RequestContent => Self::Request,
            Self::Response => Self::RequestContent,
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

    /// Isi lengkap tab ini sebagai teks biasa.
    pub fn text(self, response: &ZapResponse) -> Cow<'_, str> {
        match self {
            Self::Body => Cow::Borrowed(&response.body),
            Self::Headers => Cow::Owned(response.header_text()),
        }
    }
}

/// Pesan singkat di status bar.
#[derive(Debug)]
pub struct Notice {
    pub text: String,
    pub is_error: bool,
}

impl Notice {
    fn info(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            is_error: false,
        }
    }

    fn error(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            is_error: true,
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
    pub headers: PairEditor,
    pub query: PairEditor,
    pub body: BodyEditor,
    pub auth: AuthEditor,
    // Isi saat dibuka atau terakhir disimpan, untuk mengenali editan.
    original: SavedRequest,
}

impl Draft {
    fn empty() -> Self {
        Self::new(None, blank_request())
    }

    /// Lepaskan dari koleksi tanpa mengubah isi layar. Isinya jadi terhitung belum disimpan.
    fn detach(&mut self) {
        self.name = None;
        self.original = blank_request();
    }

    fn new(name: Option<String>, saved: SavedRequest) -> Self {
        Self {
            name,
            method: saved.method.clone(),
            url: TextInput::new(&saved.url),
            headers: PairEditor::new(saved.headers.iter().map(|header| header_pair(header))),
            query: PairEditor::new(
                saved
                    .query
                    .iter()
                    .map(|param| (param.name.as_str(), param.value.as_str())),
            ),
            body: BodyEditor::new(saved.body.as_deref().unwrap_or_default()),
            auth: AuthEditor::new(saved.auth.as_ref()),
            original: saved,
        }
    }

    /// Isi layar berbeda dari yang tersimpan. Dipanggil setiap gambar ulang, jadi
    /// dibandingkan per bagian tanpa menyalin body.
    pub fn is_modified(&self) -> bool {
        self.method != self.original.method
            || self.url.text() != self.original.url
            || self.auth.to_auth() != self.original.auth
            || !self
                .body
                .is_same_as(self.original.body.as_deref().unwrap_or_default())
            || !same_items(
                self.header_rows(),
                self.original.headers.iter().filter(|header| {
                    let (name, value) = header_pair(header);
                    !is_blank(name, value)
                }),
                |row, header| is_same_header(row, header),
            )
            || !same_items(
                self.query.filled(),
                self.original
                    .query
                    .iter()
                    .filter(|param| !is_blank(&param.name, &param.value)),
                |(name, value), param| name == param.name && value == param.value,
            )
    }

    /// Baris kesalahan JSON di body, kalau Content-Type-nya JSON.
    pub fn json_error_line(&mut self) -> Option<usize> {
        let is_json = self
            .header_rows()
            .any(|(name, value)| name.eq_ignore_ascii_case("content-type") && is_json_type(value));
        if is_json {
            self.body.json_error_line()
        } else {
            None
        }
    }

    /// Ada header Authorization yang tidak akan dikirim, karena diganti oleh auth.
    pub fn ignores_header(&self) -> bool {
        self.auth.kind() != AuthKind::None
            && self.header_rows().any(|(name, _)| is_authorization(name))
    }

    /// Tabel milik tab ini, kalau tab-nya berupa tabel.
    pub fn table_mut(&mut self, tab: RequestTab) -> Option<&mut PairEditor> {
        match tab {
            RequestTab::Headers => Some(&mut self.headers),
            RequestTab::Query => Some(&mut self.query),
            RequestTab::Body | RequestTab::Auth => None,
        }
    }

    /// Isi layar dalam bentuk yang bisa dikirim atau disimpan.
    pub fn to_saved(&self) -> SavedRequest {
        SavedRequest {
            method: self.method.clone(),
            url: self.url.text().to_string(),
            query: self
                .query
                .filled()
                .map(|(name, value)| QueryParam {
                    name: name.to_string(),
                    value: value.to_string(),
                })
                .collect(),
            headers: self
                .header_rows()
                .map(|(name, value)| format!("{name}: {value}"))
                .collect(),
            body: (!self.body.is_empty()).then(|| self.body.text()),
            auth: self.auth.to_auth(),
        }
    }

    fn header_rows(&self) -> impl Iterator<Item = (&str, &str)> {
        self.headers
            .filled()
            .map(|(name, value)| (name.trim(), value.trim()))
    }
}

fn blank_request() -> SavedRequest {
    SavedRequest {
        method: HttpMethod::Get.as_str().to_string(),
        url: String::new(),
        query: Vec::new(),
        headers: Vec::new(),
        body: None,
        auth: None,
    }
}

/// Nama dan nilai dari header tersimpan. Tanpa titik dua, seluruhnya jadi nama.
fn header_pair(header: &str) -> (&str, &str) {
    split_header(header).unwrap_or((header.trim(), ""))
}

// Sama kalau header tersimpan terbaca sebagai baris ini, atau baris ini akan ditulis
// persis begitu. Yang kedua perlu untuk nama yang mengandung titik dua.
fn is_same_header((name, value): (&str, &str), header: &str) -> bool {
    header_pair(header) == (name, value)
        || header
            .strip_prefix(name)
            .and_then(|rest| rest.strip_prefix(": "))
            == Some(value)
}

fn same_items<A: Copy, B: Copy>(
    mut left: impl Iterator<Item = A>,
    mut right: impl Iterator<Item = B>,
    same: impl Fn(A, B) -> bool,
) -> bool {
    loop {
        match (left.next(), right.next()) {
            (None, None) => return true,
            (Some(a), Some(b)) if same(a, b) => {}
            _ => return false,
        }
    }
}

#[derive(Debug)]
pub struct App {
    pub mode: AppMode,
    // Tampil sampai tombol berikutnya ditekan.
    pub notice: Option<Notice>,
    pub should_quit: bool,
    // Menurut gambar terakhir.
    pub screen: ScreenSize,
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
    // Hasil pembungkusan isi tab response, dihitung ulang saat isi atau lebar panel berubah.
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
            screen: ScreenSize::Full,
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

    /// Panel yang tampil di layar `Compact`, dinyatakan sebagai fokusnya.
    pub fn compact_panel(&self) -> Focus {
        match self.focus {
            // URL bar selalu tampil, jadi ruang sisanya untuk hasil pengiriman kalau ada.
            Focus::UrlBar
                if matches!(self.status, AppStatus::Idle) && self.active_response.is_none() =>
            {
                Focus::Request
            }
            Focus::UrlBar => Focus::Response,
            Focus::RequestContent => Focus::Request,
            panel => panel,
        }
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

    pub fn enter_content(&mut self) {
        self.focus = Focus::RequestContent;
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
                purpose: NamePurpose::Save { next },
            };
            return;
        };
        if !self.draft.is_modified() {
            self.notice = Some(Notice::info("Tidak ada perubahan"));
            return;
        }

        let saved = self.draft.to_saved();
        match self.storage.update_request(&name, &saved) {
            Ok(collection) => self.finish_save(name, saved, collection, next),
            Err(e) => self.fail_save(&e),
        }
    }

    /// Simpan request baru, atau ganti nama request, dengan nama dari popup.
    pub fn submit_name(&mut self) {
        let AppMode::NamePopUp { input, purpose, .. } = &self.mode else {
            return;
        };
        let name = input.text().trim().to_string();
        let result = match purpose.clone() {
            NamePurpose::Save { next } => {
                let saved = self.draft.to_saved();
                self.storage
                    .add_request(&name, &saved)
                    .map(|collection| self.finish_save(name, saved, collection, next))
            }
            NamePurpose::Rename { old } => self
                .storage
                .rename_request(&old, &name)
                .map(|collection| self.finish_rename(&old, name, collection)),
        };
        match (result, &mut self.mode) {
            (Ok(()), _) => {}
            (
                Err(e @ (ZapError::EmptyName | ZapError::NameTaken)),
                AppMode::NamePopUp { error, .. },
            ) => *error = Some(e.to_string()),
            (Err(e), _) => self.fail_save(&e),
        }
    }

    pub fn open_rename_popup(&mut self) {
        if let Some((name, _)) = self.saved_requests.get(self.selected_index) {
            self.mode = AppMode::NamePopUp {
                input: TextInput::new(name),
                error: None,
                purpose: NamePurpose::Rename { old: name.clone() },
            };
        }
    }

    // Editan di layar tidak disentuh, walaupun yang diganti namanya sedang dibuka.
    fn finish_rename(
        &mut self,
        old: &str,
        new: String,
        collection: BTreeMap<String, SavedRequest>,
    ) {
        self.saved_requests = collection.into_iter().collect();
        self.selected_index = self.position_of(&new).unwrap_or(0);
        self.notice = Some(Notice::info(format!("Nama diganti: {new}")));
        if self.draft.name.as_deref() == Some(old) {
            self.draft.name = Some(new);
        }
        self.mode = AppMode::Normal;
    }

    pub fn open_delete_popup(&mut self) {
        if let Some((name, _)) = self.saved_requests.get(self.selected_index) {
            self.mode = AppMode::DeletePopUp { name: name.clone() };
        }
    }

    /// Hapus request yang disebut di popup konfirmasi.
    pub fn confirm_delete(&mut self) {
        let AppMode::DeletePopUp { name } = &self.mode else {
            return;
        };
        let name = name.clone();
        match self.storage.delete_request(&name) {
            Ok(collection) => {
                self.saved_requests = collection.into_iter().collect();
                // Item berikutnya naik ke posisi ini, kecuali kalau yang terakhir dihapus.
                let last = self.saved_requests.len().saturating_sub(1);
                self.selected_index = self.selected_index.min(last);
                if self.draft.name.as_ref() == Some(&name) {
                    self.draft.detach();
                }
                self.notice = Some(Notice::info(format!("Terhapus: {name}")));
                self.mode = AppMode::Normal;
            }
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
        self.notice = Some(Notice::info(format!("Tersimpan: {name}")));
        self.draft.name = Some(name);
        self.draft.original = saved;
        self.mode = AppMode::Normal;
        if let Some(next) = next {
            self.run_step(next);
        }
    }

    // Koleksi dan editan di layar tetap, dan aksi yang menunggu sengaja tidak dilanjutkan.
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
        matches!(self.status, AppStatus::Idle) && self.active_response.is_some()
    }

    fn show_response_tab(&mut self, tab: ResponseTab) {
        if self.response_tab != tab {
            self.response_tab = tab;
            self.response_rows = None;
            self.scroll_position = 0;
        }
    }

    /// Isi tab response yang aktif untuk disalin, atau pesan kalau tidak ada isinya.
    pub fn text_to_copy(&mut self) -> Option<(ResponseTab, String)> {
        let tab = self.response_tab;
        let Some(response) = &self.active_response else {
            self.notice = Some(Notice::info("Belum ada response untuk disalin"));
            return None;
        };
        let text = tab.text(response);
        if text.is_empty() {
            let label = tab.label();
            self.notice = Some(Notice::info(format!(
                "{label} kosong, tidak ada yang disalin"
            )));
            return None;
        }
        Some((tab, text.into_owned()))
    }

    pub fn finish_copy(&mut self, tab: ResponseTab, result: Result<(), ZapError>) {
        self.notice = Some(match result {
            Ok(()) => Notice::info(format!("{} tersalin ke clipboard", tab.label())),
            Err(e) => Notice::error(e.to_string()),
        });
    }

    pub fn tab_left(&mut self) {
        match self.focus {
            Focus::Request => self.request_tab = self.request_tab.left(),
            // Baris tab Response baru ada setelah ada response.
            Focus::Response if self.active_response.is_some() => {
                self.show_response_tab(ResponseTab::Body);
            }
            _ => {}
        }
    }

    pub fn tab_right(&mut self) {
        match self.focus {
            Focus::Request => self.request_tab = self.request_tab.right(),
            Focus::Response if self.active_response.is_some() => {
                self.show_response_tab(ResponseTab::Headers);
            }
            _ => {}
        }
    }
}
