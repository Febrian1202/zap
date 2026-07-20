pub mod app;

use app::App;
use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    widgets::{Block, Borders, List, ListItem, Paragraph},
};
use std::io;

pub fn run_app() -> Result<(), Box<dyn std::error::Error>> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();

    // Event loop utama
    loop {
        // Render UI
        terminal.draw(|f| draw_ui(f, &mut app))?;

        // Baca input keyboard
        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Char('q') => app.should_quit = true,
                KeyCode::Up => app.move_up(),
                KeyCode::Down => app.move_down(),
                _ => {}
            }
        }

        if app.should_quit {
            break;
        }
    }

    // Kembalikan terminal ke kondisi semula
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    Ok(())
}

fn draw_ui(f: &mut ratatui::Frame, app: &mut App) {
    // Bagi layar jadi dua secara horizontal (kiri 30%, kanan 70%)
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(30), Constraint::Percentage(70)])
        .split(f.area());

    // Panel Kiri: List of saved request (Dummy)
    let items: Vec<ListItem> = app
        .dummy_items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let content = if i == app.selected_index {
                format!(">> {}", item) // Beri tanda jika sedang dipilih
            } else {
                format!("   {}", item)
            };
            ListItem::new(content)
        })
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .title(" Saved Requests ")
                .borders(Borders::ALL),
        )
        .highlight_style(Style::default().fg(Color::Yellow));

    // Render list di area kiri (chunks[0])
    f.render_widget(list, chunks[0]);

    // Panel Kanan: Area Detail/Response (Dummy)
    let detail_text = format!(
        "Detail untuk item ke-{}\n\nIni Adalah panel kanan tempat nanti kita melihat hasil HTTP Response.",
        app.selected_index
    );

    let detail_panel = Paragraph::new(detail_text).block(
        Block::default()
            .title(" Details / Response")
            .borders(Borders::ALL),
    );

    // Render detail di area kanan (chunks[1])
    f.render_widget(detail_panel, chunks[1]);
}
