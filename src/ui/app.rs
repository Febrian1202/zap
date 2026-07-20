pub struct App {
    pub should_quit: bool,
    pub selected_index: usize,
    pub dummy_items: Vec<String>,
}

impl App {
    pub fn new() -> Self {
        Self {
            should_quit: false,
            selected_index: 0,
            dummy_items: vec![
                "Request A".to_string(),
                "Request B".to_string(),
                "Request C".to_string(),
            ],
        }
    }

    pub fn move_up(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
        }
    }

    pub fn move_down(&mut self) {
        if self.selected_index < self.dummy_items.len() - 1 {
            self.selected_index += 1;
        }
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}
