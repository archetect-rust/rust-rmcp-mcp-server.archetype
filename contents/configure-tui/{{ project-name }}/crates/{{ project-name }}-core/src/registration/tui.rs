//! Terminal UI for configuration management.

use super::{Assistant, RegistrationLevel, RegistrationManager};
use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
    Frame, Terminal,
};
use std::io::stdout;

/// Runs the simple TUI (registration only).
pub async fn run_simple() -> Result<()> {
    let mut app = SimpleApp::new()?;
    app.run().await
}

/// Runs the enhanced TUI (with config editing).
pub async fn run_enhanced() -> Result<()> {
    // For now, fall back to simple TUI
    // TODO: Implement enhanced TUI with config editing
    run_simple().await
}

struct SimpleApp {
    manager: RegistrationManager,
    items: Vec<RegistrationItem>,
    state: ListState,
    has_changes: bool,
}

struct RegistrationItem {
    assistant: Assistant,
    level: RegistrationLevel,
    is_registered: bool,
    should_register: bool,
}

impl SimpleApp {
    fn new() -> Result<Self> {
        let manager = RegistrationManager::new()?;
        let mut items = Vec::new();

        for assistant in Assistant::all() {
            for level in RegistrationLevel::all() {
                let is_registered = manager.is_registered(*assistant, *level)?;
                items.push(RegistrationItem {
                    assistant: *assistant,
                    level: *level,
                    is_registered,
                    should_register: is_registered,
                });
            }
        }

        let mut state = ListState::default();
        state.select(Some(0));

        Ok(Self {
            manager,
            items,
            state,
            has_changes: false,
        })
    }

    async fn run(&mut self) -> Result<()> {
        stdout().execute(EnterAlternateScreen)?;
        enable_raw_mode()?;

        let backend = CrosstermBackend::new(stdout());
        let mut terminal = Terminal::new(backend)?;

        let result = self.event_loop(&mut terminal).await;

        disable_raw_mode()?;
        stdout().execute(LeaveAlternateScreen)?;

        result
    }

    async fn event_loop(&mut self, terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>) -> Result<()> {
        loop {
            terminal.draw(|f| self.ui(f))?;

            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }

                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => {
                        if self.has_changes {
                            // TODO: Prompt to save
                        }
                        return Ok(());
                    }
                    KeyCode::Up | KeyCode::Char('k') => self.previous(),
                    KeyCode::Down | KeyCode::Char('j') => self.next(),
                    KeyCode::Char(' ') | KeyCode::Enter => self.toggle(),
                    KeyCode::Char('s') if key.modifiers.contains(event::KeyModifiers::CONTROL) => {
                        self.save()?;
                    }
                    _ => {}
                }
            }
        }
    }

    fn ui(&mut self, f: &mut Frame) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Min(0),
                Constraint::Length(3),
            ])
            .split(f.area());

        // Title
        let title = Paragraph::new("{{ project-name }} Configuration")
            .style(Style::default().add_modifier(Modifier::BOLD))
            .block(Block::default().borders(Borders::ALL));
        f.render_widget(title, chunks[0]);

        // Registration list
        let items: Vec<ListItem> = self.items.iter().map(|item| {
            let marker = if item.should_register { "[x]" } else { "[ ]" };
            let changed = if item.is_registered != item.should_register { "*" } else { " " };
            let path = self.manager.config_path(item.assistant, item.level)
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "(unavailable)".to_string());

            let line = Line::from(vec![
                Span::raw(format!("{} {} ", marker, changed)),
                Span::styled(
                    format!("{:20}", format!("{} - {}", item.assistant.display_name(), item.level.name())),
                    Style::default().add_modifier(Modifier::BOLD),
                ),
                Span::raw(path),
            ]);
            ListItem::new(line)
        }).collect();

        let list = List::new(items)
            .block(Block::default().borders(Borders::ALL).title("Registration"))
            .highlight_style(Style::default().bg(Color::DarkGray))
            .highlight_symbol("> ");

        f.render_stateful_widget(list, chunks[1], &mut self.state);

        // Help
        let help_text = if self.has_changes {
            "↑↓ Navigate  Space Toggle  Ctrl+S Save  q Quit (unsaved changes!)"
        } else {
            "↑↓ Navigate  Space Toggle  Ctrl+S Save  q Quit"
        };
        let help = Paragraph::new(help_text)
            .style(Style::default().fg(Color::Gray))
            .block(Block::default().borders(Borders::ALL));
        f.render_widget(help, chunks[2]);
    }

    fn next(&mut self) {
        let i = match self.state.selected() {
            Some(i) => {
                if i >= self.items.len() - 1 {
                    0
                } else {
                    i + 1
                }
            }
            None => 0,
        };
        self.state.select(Some(i));
    }

    fn previous(&mut self) {
        let i = match self.state.selected() {
            Some(i) => {
                if i == 0 {
                    self.items.len() - 1
                } else {
                    i - 1
                }
            }
            None => 0,
        };
        self.state.select(Some(i));
    }

    fn toggle(&mut self) {
        if let Some(i) = self.state.selected() {
            self.items[i].should_register = !self.items[i].should_register;
            self.has_changes = self.items.iter().any(|item| item.is_registered != item.should_register);
        }
    }

    fn save(&mut self) -> Result<()> {
        for item in &mut self.items {
            if item.is_registered != item.should_register {
                if item.should_register {
                    self.manager.register(item.assistant, item.level)?;
                } else {
                    self.manager.unregister(item.assistant, item.level)?;
                }
                item.is_registered = item.should_register;
            }
        }
        self.has_changes = false;
        Ok(())
    }
}
