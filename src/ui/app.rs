use crate::core::response::ZapResponse;
use crate::core::storage::{Environment, SavedRequest};

pub enum AppStatus {
    Idle,
    Loading,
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
            active_panel: ActivePanel::List,
            scroll_position: 0,
            environments,
            selected_env_index: None,
            popup_scroll_index: 0,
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
