//! TUI 界面模块

use byte_pass_core::{model, vault, commands};
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Frame, Terminal,
};
use std::io;

/// TUI 应用状态
struct App {
    entries: Vec<model::Entry>,
    selected_index: usize,
    search_query: String,
    input_mode: InputMode,
    should_quit: bool,
}

enum InputMode {
    Normal,
    Search,
}

impl App {
    fn new() -> Self {
        Self {
            entries: Vec::new(),
            selected_index: 0,
            search_query: String::new(),
            input_mode: InputMode::Normal,
            should_quit: false,
        }
    }

    fn load_entries(&mut self) {
        // TODO: 需要从解锁的 vault 中加载条目
        // 这里暂时使用空列表
        self.entries = Vec::new();
    }

    fn filtered_entries(&self) -> Vec<&model::Entry> {
        if self.search_query.is_empty() {
            return self.entries.iter().collect();
        }

        let query = self.search_query.to_lowercase();
        self.entries
            .iter()
            .filter(|e| {
                e.title.to_lowercase().contains(&query)
                    || e.username.to_lowercase().contains(&query)
                    || e.url.to_lowercase().contains(&query)
            })
            .collect()
    }

    fn next(&mut self) {
        let filtered = self.filtered_entries();
        if !filtered.is_empty() {
            self.selected_index = (self.selected_index + 1) % filtered.len();
        }
    }

    fn previous(&mut self) {
        let filtered = self.filtered_entries();
        if !filtered.is_empty() {
            if self.selected_index > 0 {
                self.selected_index -= 1;
            } else {
                self.selected_index = filtered.len() - 1;
            }
        }
    }
}

/// 运行 TUI 界面
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    // 设置终端
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // 创建应用
    let mut app = App::new();
    app.load_entries();

    // 主循环
    loop {
        terminal.draw(|f| ui(f, &app))?;

        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                match app.input_mode {
                    InputMode::Normal => match key.code {
                        KeyCode::Char('q') => {
                            app.should_quit = true;
                        }
                        KeyCode::Char('/') => {
                            app.input_mode = InputMode::Search;
                        }
                        KeyCode::Down | KeyCode::Char('j') => {
                            app.next();
                        }
                        KeyCode::Up | KeyCode::Char('k') => {
                            app.previous();
                        }
                        KeyCode::Enter => {
                            // TODO: 打开条目详情
                        }
                        KeyCode::Char('c') => {
                            // TODO: 复制密码到剪贴板
                        }
                        _ => {}
                    },
                    InputMode::Search => match key.code {
                        KeyCode::Esc => {
                            app.input_mode = InputMode::Normal;
                            app.search_query.clear();
                        }
                        KeyCode::Enter => {
                            app.input_mode = InputMode::Normal;
                        }
                        KeyCode::Char(c) => {
                            app.search_query.push(c);
                        }
                        KeyCode::Backspace => {
                            app.search_query.pop();
                        }
                        _ => {}
                    },
                }
            }
        }

        if app.should_quit {
            break;
        }
    }

    // 恢复终端
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    Ok(())
}

fn ui(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(f.area());

    // 搜索栏
    let search_style = match app.input_mode {
        InputMode::Search => Style::default().fg(Color::Yellow),
        InputMode::Normal => Style::default(),
    };
    let search_block = Block::default()
        .borders(Borders::ALL)
        .title("搜索")
        .style(search_style);
    let search_text = if app.search_query.is_empty() && matches!(app.input_mode, InputMode::Normal) {
        "按 / 开始搜索..."
    } else {
        &app.search_query
    };
    let search_paragraph = Paragraph::new(search_text).block(search_block);
    f.render_widget(search_paragraph, chunks[0]);

    // 条目列表
    let filtered = app.filtered_entries();
    let items: Vec<ListItem> = filtered
        .iter()
        .enumerate()
        .map(|(i, entry)| {
            let style = if i == app.selected_index {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::White)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };

            let content = Line::from(vec![
                Span::styled(&entry.title, style),
                Span::raw("  "),
                Span::styled(&entry.username, Style::default().fg(Color::Gray)),
            ]);

            ListItem::new(content)
        })
        .collect();

    let list_block = Block::default()
        .borders(Borders::ALL)
        .title(format!("条目 ({})", filtered.len()));
    let list = List::new(items).block(list_block);
    f.render_widget(list, chunks[1]);

    // 状态栏
    let status_text = match app.input_mode {
        InputMode::Normal => "q: 退出 | /: 搜索 | ↑↓: 导航 | Enter: 打开 | c: 复制",
        InputMode::Search => "Esc: 取消 | Enter: 确认",
    };
    let status_block = Block::default()
        .borders(Borders::ALL)
        .title("快捷键");
    let status_paragraph = Paragraph::new(status_text).block(status_block);
    f.render_widget(status_paragraph, chunks[2]);
}
