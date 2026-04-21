//! TUI 界面模块（ratatui + crossterm）

use byte_pass_core::{commands, model};
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Padding, Paragraph, Wrap},
    Frame, Terminal,
};
use std::io;

/// TUI 应用状态
struct App {
    entries: Vec<model::Entry>,
    categories: Vec<String>,
    tags: Vec<String>,
    master_key: zeroize::Zeroizing<Vec<u8>>,
    vault_name: String,
    selected_index: usize,
    search_query: String,
    input_mode: InputMode,
    show_detail: bool,
    status_msg: String,
    should_quit: bool,
}

#[derive(PartialEq)]
enum InputMode {
    Normal,
    Search,
}

impl App {
    fn new(data: model::VaultData, master_key: zeroize::Zeroizing<Vec<u8>>, vault_name: String) -> Self {
        Self {
            entries: data.entries,
            categories: data.categories,
            tags: data.tags,
            master_key,
            vault_name,
            selected_index: 0,
            search_query: String::new(),
            input_mode: InputMode::Normal,
            show_detail: false,
            status_msg: String::new(),
            should_quit: false,
        }
    }

    fn filtered_indices(&self) -> Vec<usize> {
        if self.search_query.is_empty() {
            return (0..self.entries.len()).filter(|&i| !self.entries[i].archived).collect();
        }
        let q = self.search_query.to_lowercase();
        self.entries
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                !e.archived
                    && (e.title.to_lowercase().contains(&q)
                        || e.username.to_lowercase().contains(&q)
                        || e.url.to_lowercase().contains(&q)
                        || e.category.to_lowercase().contains(&q)
                        || e.note.to_lowercase().contains(&q)
                        || e.tags.iter().any(|t| t.to_lowercase().contains(&q)))
            })
            .map(|(i, _)| i)
            .collect()
    }

    fn selected_entry(&self) -> Option<&model::Entry> {
        let indices = self.filtered_indices();
        indices.get(self.selected_index).map(|&i| &self.entries[i])
    }

    fn next(&mut self) {
        let len = self.filtered_indices().len();
        if len > 0 {
            self.selected_index = (self.selected_index + 1) % len;
        }
    }

    fn prev(&mut self) {
        let len = self.filtered_indices().len();
        if len > 0 {
            self.selected_index = if self.selected_index > 0 {
                self.selected_index - 1
            } else {
                len - 1
            };
        }
    }

    fn copy_password(&mut self) {
        if let Some(entry) = self.selected_entry() {
            match commands::copy_to_clipboard(&entry.password) {
                Ok(_) => {
                    self.status_msg = format!("✓ 密码已复制: {}", entry.title);
                }
                Err(e) => {
                    self.status_msg = format!("✗ 复制失败: {}", e);
                }
            }
        }
    }

    fn copy_username(&mut self) {
        if let Some(entry) = self.selected_entry() {
            match commands::copy_to_clipboard(&entry.username) {
                Ok(_) => {
                    self.status_msg = format!("✓ 用户名已复制: {}", entry.title);
                }
                Err(e) => {
                    self.status_msg = format!("✗ 复制失败: {}", e);
                }
            }
        }
    }

    fn toggle_archive(&mut self) {
        if let Some(entry) = self.selected_entry() {
            let id = entry.id.clone();
            let title = entry.title.clone();
            match commands::toggle_archive(&mut self.entries, &id) {
                Ok(archived) => {
                    self.status_msg = if archived {
                        format!("✓ 已归档: {}", title)
                    } else {
                        format!("✓ 已取消归档: {}", title)
                    };
                    self.save();
                }
                Err(e) => {
                    self.status_msg = format!("✗ 操作失败: {}", e);
                }
            }
        }
    }

    fn save(&self) {
        let data = model::VaultData {
            entries: self.entries.clone(),
            categories: self.categories.clone(),
            tags: self.tags.clone(),
        };
        if let Err(e) = byte_pass_core::vault::save_vault(&self.vault_name, &data, &self.master_key) {
            eprintln!("警告: 自动保存失败 - {}", e);
        }
    }
}

/// 运行 TUI 界面
pub fn run(
    data: model::VaultData,
    master_key: zeroize::Zeroizing<Vec<u8>>,
    vault_name: String,
) -> Result<(), Box<dyn std::error::Error>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new(data, master_key, vault_name);

    loop {
        terminal.draw(|f| ui(f, &mut app))?;

        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                match app.input_mode {
                    InputMode::Normal => match key.code {
                        KeyCode::Char('q') => {
                            app.should_quit = true;
                        }
                        KeyCode::Char('/') => {
                            app.input_mode = InputMode::Search;
                            app.search_query.clear();
                        }
                        KeyCode::Down | KeyCode::Char('j') => app.next(),
                        KeyCode::Up | KeyCode::Char('k') => app.prev(),
                        KeyCode::Enter | KeyCode::Char(' ') => {
                            app.show_detail = !app.show_detail;
                        }
                        KeyCode::Char('c') => app.copy_password(),
                        KeyCode::Char('u') => app.copy_username(),
                        KeyCode::Char('a') => app.toggle_archive(),
                        KeyCode::Char('h') => {
                            app.show_detail = false;
                        }
                        KeyCode::Char('l') => {
                            app.show_detail = true;
                        }
                        _ => {}
                    },
                    InputMode::Search => match key.code {
                        KeyCode::Esc => {
                            app.input_mode = InputMode::Normal;
                            app.search_query.clear();
                            app.selected_index = 0;
                        }
                        KeyCode::Enter => {
                            app.input_mode = InputMode::Normal;
                            app.selected_index = 0;
                        }
                        KeyCode::Char(c) => {
                            app.search_query.push(c);
                            app.selected_index = 0;
                        }
                        KeyCode::Backspace => {
                            app.search_query.pop();
                            app.selected_index = 0;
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
            Constraint::Length(1),
        ])
        .split(f.area());

    // 搜索栏
    render_search(f, app, chunks[0]);

    // 主内容区
    let main_chunks = if app.show_detail {
        Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
            .split(chunks[1])
    } else {
        Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(100)])
            .split(chunks[1])
    };

    render_list(f, app, main_chunks[0]);

    if app.show_detail && main_chunks.len() > 1 {
        render_detail(f, app, main_chunks[1]);
    }

    // 状态栏
    render_status(f, app, chunks[2]);
}

fn render_search(f: &mut Frame, app: &App, area: Rect) {
    let style = if app.input_mode == InputMode::Search {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default()
    };
    let block = Block::default()
        .borders(Borders::ALL)
        .title(format!(" byte-pass [{}]", app.vault_name))
        .style(style);
    let text = if app.search_query.is_empty() && app.input_mode == InputMode::Normal {
        "按 / 开始搜索...".to_string()
    } else {
        format!("/{}", app.search_query)
    };
    f.render_widget(Paragraph::new(text).block(block), area);
}

fn render_list(f: &mut Frame, app: &App, area: Rect) {
    let indices = app.filtered_indices();
    let items: Vec<ListItem> = indices
        .iter()
        .enumerate()
        .map(|(list_i, &entry_i)| {
            let entry = &app.entries[entry_i];
            let selected = list_i == app.selected_index;

            let style = if selected {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::White)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };

            let cat_span = if !entry.category.is_empty() {
                Span::styled(
                    format!(" [{}]", entry.category),
                    Style::default().fg(Color::Blue),
                )
            } else {
                Span::raw("")
            };

            let fav_span = if entry.favorite {
                Span::styled(" ★", Style::default().fg(Color::Yellow))
            } else {
                Span::raw("")
            };

            let content = Line::from(vec![
                Span::styled(&entry.title, style),
                Span::styled(
                    format!("  {}", entry.username),
                    Style::default().fg(Color::Gray),
                ),
                cat_span,
                fav_span,
            ]);

            ListItem::new(content)
        })
        .collect();

    let title = if app.search_query.is_empty() {
        format!("条目 ({})", indices.len())
    } else {
        format!("搜索 ({}/{})", indices.len(), app.entries.len())
    };

    let block = Block::default().borders(Borders::ALL).title(title);
    let list = List::new(items).block(block).highlight_style(
        Style::default()
            .fg(Color::Black)
            .bg(Color::White)
            .add_modifier(Modifier::BOLD),
    );
    f.render_widget(list, area);
}

fn render_detail(f: &mut Frame, app: &App, area: Rect) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title("详情")
        .padding(Padding::new(2, 2, 1, 1));

    if let Some(entry) = app.selected_entry() {
        let mut lines: Vec<Line> = Vec::new();

        lines.push(Line::from(vec![
            Span::styled("标题:   ", Style::default().fg(Color::Gray)),
            Span::styled(&entry.title, Style::default().add_modifier(Modifier::BOLD)),
        ]));
        lines.push(Line::from(""));

        lines.push(Line::from(vec![
            Span::styled("用户名: ", Style::default().fg(Color::Gray)),
            Span::raw(&entry.username),
            Span::styled(" [u]", Style::default().fg(Color::DarkGray)),
        ]));

        lines.push(Line::from(vec![
            Span::styled("密码:   ", Style::default().fg(Color::Gray)),
            Span::styled("••••••••", Style::default().fg(Color::Yellow)),
            Span::styled(" [c]", Style::default().fg(Color::DarkGray)),
        ]));

        if !entry.url.is_empty() {
            lines.push(Line::from(vec![
                Span::styled("URL:    ", Style::default().fg(Color::Gray)),
                Span::styled(&entry.url, Style::default().fg(Color::Cyan)),
            ]));
        }

        if !entry.category.is_empty() {
            lines.push(Line::from(vec![
                Span::styled("分类:   ", Style::default().fg(Color::Gray)),
                Span::styled(&entry.category, Style::default().fg(Color::Blue)),
            ]));
        }

        if !entry.tags.is_empty() {
            lines.push(Line::from(vec![
                Span::styled("标签:   ", Style::default().fg(Color::Gray)),
                Span::styled(entry.tags.join(", "), Style::default().fg(Color::Magenta)),
            ]));
        }

        if entry.archived {
            lines.push(Line::from(vec![
                Span::styled("状态:   ", Style::default().fg(Color::Gray)),
                Span::styled("已归档 [a 取消]", Style::default().fg(Color::Yellow)),
            ]));
        } else {
            lines.push(Line::from(vec![
                Span::styled("状态:   ", Style::default().fg(Color::Gray)),
                Span::styled("正常 [a 归档]", Style::default().fg(Color::DarkGray)),
            ]));
        }

        if !entry.totp_secret.is_empty() {
            match commands::generate_totp(&entry.totp_secret) {
                Ok((code, remaining)) => {
                    lines.push(Line::from(""));
                    lines.push(Line::from(vec![
                        Span::styled("TOTP:   ", Style::default().fg(Color::Gray)),
                        Span::styled(
                            code,
                            Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
                        ),
                        Span::styled(format!(" ({}s)", remaining), Style::default().fg(Color::DarkGray)),
                    ]));
                }
                Err(_) => {
                    lines.push(Line::from(""));
                    lines.push(Line::from(Span::styled(
                        "TOTP:   错误",
                        Style::default().fg(Color::Red),
                    )));
                }
            }
        }

        if !entry.note.is_empty() {
            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled(
                "备注:",
                Style::default().fg(Color::Gray),
            )));
            for line in entry.note.lines() {
                lines.push(Line::from(Span::raw(line.to_string())));
            }
        }

        let paragraph = Paragraph::new(lines).block(block).wrap(Wrap { trim: false });
        f.render_widget(paragraph, area);
    } else {
        f.render_widget(
            Paragraph::new("选择一个条目查看详情").block(block),
            area,
        );
    }
}

fn render_status(f: &mut Frame, app: &App, area: Rect) {
    let text = if !app.status_msg.is_empty() {
        app.status_msg.clone()
    } else {
        match app.input_mode {
            InputMode::Normal => {
                "q 退出 | / 搜索 | j/k ↑↓ 导航 | Enter 详情 | c 复制密码 | u 复制用户名 | a 归档".to_string()
            }
            InputMode::Search => "Esc 取消 | Enter 确认 | 输入搜索关键词".to_string(),
        }
    };

    let style = if app.status_msg.starts_with("✓") {
        Style::default().fg(Color::Green)
    } else if app.status_msg.starts_with("✗") {
        Style::default().fg(Color::Red)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    f.render_widget(
        Paragraph::new(text).style(style),
        area,
    );
}
