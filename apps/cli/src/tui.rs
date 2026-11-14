//! TUI 界面模块（ratatui + crossterm）
//!
//! 布局：左侧分类 | 中间条目列表 | 右侧详情
//! 快捷键：q/Esc 退出 | / 搜索 | j/k 导航 | Enter 详情 | c/u 复制 | f 收藏 | a 归档 | d 删除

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

/// 计算字符串显示宽度（中文 = 2，ASCII = 1）
fn display_width(s: &str) -> usize {
    s.chars().map(|c| if c.is_ascii() { 1 } else { 2 }).sum()
}

/// 按显示宽度左对齐填充
fn pad_right(s: &str, width: usize) -> String {
    let w = display_width(s);
    if w >= width { s.to_string() } else { format!("{}{}", s, " ".repeat(width - w)) }
}

struct App {
    entries: Vec<model::Entry>,
    categories: Vec<String>,
    tags: Vec<String>,
    common_fields: Vec<model::CommonField>,
    master_key: zeroize::Zeroizing<Vec<u8>>,
    vault_name: String,
    selected_index: usize,
    selected_category: Option<usize>, // None = 全部
    search_query: String,
    input_mode: InputMode,
    focus_panel: u8, // 0=分类, 1=列表, 2=详情
    status_msg: String,
    status_time: std::time::Instant,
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
            common_fields: data.common_fields,
            master_key,
            vault_name,
            selected_index: 0,
            selected_category: None,
            search_query: String::new(),
            input_mode: InputMode::Normal,
            focus_panel: 1,
            status_msg: String::new(),
            status_time: std::time::Instant::now(),
            should_quit: false,
        }
    }

    /// 获取所有分类（含条目数）
    fn category_list(&self) -> Vec<(&str, usize)> {
        let mut list: Vec<(&str, usize)> = vec![("全部", 0)];
        let mut total = 0;
        for cat in &self.categories {
            let count = self.entries.iter().filter(|e| !e.archived && e.category == *cat).count();
            if count > 0 {
                list.push((cat.as_str(), count));
                total += count;
            }
        }
        // 条目中有但 categories 列表中没有的分类
        let known: Vec<&String> = self.categories.iter().collect();
        let mut extra: Vec<(&str, usize)> = Vec::new();
        for e in &self.entries {
            if !e.archived && !e.category.is_empty() && !known.contains(&&e.category) {
                if !extra.iter().any(|(name, _)| *name == e.category.as_str()) {
                    let count = self.entries.iter().filter(|x| !x.archived && x.category == e.category).count();
                    extra.push((e.category.as_str(), count));
                }
            }
        }
        list.append(&mut extra);
        list[0].1 = total;
        list
    }

    fn filtered_indices(&self) -> Vec<usize> {
        let cat_filter = self.selected_category.and_then(|i| {
            self.category_list().get(i).map(|(name, _)| *name)
        });

        self.entries
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                if e.archived { return false; }
                // 分类过滤
                if let Some(cat) = cat_filter {
                    if cat != "全部" && e.category != cat { return false; }
                }
                // 搜索过滤
                if !self.search_query.is_empty() {
                    let q = self.search_query.to_lowercase();
                    return e.title.to_lowercase().contains(&q)
                        || e.username.to_lowercase().contains(&q)
                        || e.url.to_lowercase().contains(&q)
                        || e.category.to_lowercase().contains(&q)
                        || e.note.to_lowercase().contains(&q)
                        || e.tags.iter().any(|t| t.to_lowercase().contains(&q));
                }
                true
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
        if len > 0 { self.selected_index = (self.selected_index + 1) % len; }
    }

    fn prev(&mut self) {
        let len = self.filtered_indices().len();
        if len > 0 {
            self.selected_index = if self.selected_index > 0 { self.selected_index - 1 } else { len - 1 };
        }
    }

    fn set_status(&mut self, msg: String) {
        self.status_msg = msg;
        self.status_time = std::time::Instant::now();
    }

    fn clear_expired_status(&mut self) {
        if !self.status_msg.is_empty() && self.status_time.elapsed() > std::time::Duration::from_millis(1500) {
            self.status_msg.clear();
        }
    }

    fn copy_password(&mut self) {
        if let Some(entry) = self.selected_entry() {
            match commands::copy_to_clipboard(&entry.password) {
                Ok(_) => self.set_status(format!("✓ 密码已复制: {}", entry.title)),
                Err(e) => self.set_status(format!("✗ 复制失败: {}", e)),
            }
        }
    }

    fn copy_username(&mut self) {
        if let Some(entry) = self.selected_entry() {
            match commands::copy_to_clipboard(&entry.username) {
                Ok(_) => self.set_status(format!("✓ 用户名已复制: {}", entry.title)),
                Err(e) => self.set_status(format!("✗ 复制失败: {}", e)),
            }
        }
    }

    fn toggle_favorite(&mut self) {
        if let Some(entry) = self.selected_entry() {
            let id = entry.id.clone();
            let title = entry.title.clone();
            match commands::toggle_favorite(&mut self.entries, &id) {
                Ok(fav) => {
                    self.set_status(if fav { format!("★ 已收藏: {}", title) } else { format!("☆ 已取消收藏: {}", title) });
                    self.save();
                }
                Err(e) => self.set_status(format!("✗ 操作失败: {}", e)),
            }
        }
    }

    fn toggle_archive(&mut self) {
        if let Some(entry) = self.selected_entry() {
            let id = entry.id.clone();
            let title = entry.title.clone();
            match commands::toggle_archive(&mut self.entries, &id) {
                Ok(archived) => {
                    self.set_status(if archived { format!("✓ 已归档: {}", title) } else { format!("✓ 已取消归档: {}", title) });
                    self.save();
                    let len = self.filtered_indices().len();
                    if self.selected_index >= len && len > 0 {
                        self.selected_index = len - 1;
                    }
                }
                Err(e) => self.set_status(format!("✗ 操作失败: {}", e)),
            }
        }
    }

    fn save(&self) {
        let data = model::VaultData {
            entries: self.entries.clone(),
            categories: self.categories.clone(),
            tags: self.tags.clone(),
            common_fields: self.common_fields.clone(),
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

    // 自动锁定：与桌面端共用 config.auto_lock_minutes（0 = 关闭）。
    // TUI 事件读取阻塞，同样采用"按键到达时检查"；超时直接退出
    // （密钥随进程退出销毁），重新进入需再次解锁。
    let lock_timeout = std::time::Duration::from_secs(
        byte_pass_core::vault::load_config().auto_lock_minutes as u64 * 60,
    );
    let mut last_activity = std::time::Instant::now();
    let mut locked_exit = false;

    loop {
        app.clear_expired_status();
        terminal.draw(|f| ui(f, &mut app))?;

        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                // 闲置超时检查（q/Esc 退出除外）
                let is_quit = matches!(key.code, KeyCode::Char('q') | KeyCode::Esc);
                if !lock_timeout.is_zero() && last_activity.elapsed() > lock_timeout && !is_quit {
                    locked_exit = true;
                    app.should_quit = true;
                }
                last_activity = std::time::Instant::now();
                match app.input_mode {
                    InputMode::Normal => match key.code {
                        KeyCode::Char('q') | KeyCode::Esc => app.should_quit = true,
                        KeyCode::Char('/') => {
                            app.input_mode = InputMode::Search;
                            app.search_query.clear();
                        }
                        // 左右切换焦点面板
                        KeyCode::Left | KeyCode::Char('h') => {
                            if app.focus_panel > 0 { app.focus_panel -= 1; }
                        }
                        KeyCode::Right | KeyCode::Char('l') => {
                            if app.focus_panel < 2 { app.focus_panel += 1; }
                        }
                        // 上下导航（列表/分类面板）
                        KeyCode::Down | KeyCode::Char('j') => {
                            if app.focus_panel == 0 {
                                // 分类面板：切换分类
                                let cats = app.category_list();
                                if !cats.is_empty() {
                                    let current = app.selected_category.unwrap_or(0);
                                    app.selected_category = Some((current + 1) % cats.len());
                                    app.selected_index = 0;
                                }
                            } else {
                                app.next();
                            }
                        }
                        KeyCode::Up | KeyCode::Char('k') => {
                            if app.focus_panel == 0 {
                                let cats = app.category_list();
                                if !cats.is_empty() {
                                    let current = app.selected_category.unwrap_or(0);
                                    app.selected_category = Some(if current > 0 { current - 1 } else { cats.len() - 1 });
                                    app.selected_index = 0;
                                }
                            } else {
                                app.prev();
                            }
                        }
                        KeyCode::Enter | KeyCode::Char(' ') => {
                            if app.focus_panel == 1 { app.focus_panel = 2; }
                        }
                        KeyCode::Char('c') => app.copy_password(),
                        KeyCode::Char('u') => app.copy_username(),
                        KeyCode::Char('f') => app.toggle_favorite(),
                        KeyCode::Char('a') => app.toggle_archive(),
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

        if app.should_quit { break; }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen, DisableMouseCapture)?;
    terminal.show_cursor()?;
    if locked_exit {
        println!("⏱ 闲置超过 {} 分钟，已自动锁定退出；重新运行 bp tui 并解锁继续", lock_timeout.as_secs() / 60);
    }
    Ok(())
}

fn ui(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0), Constraint::Length(1)])
        .split(f.area());

    render_search(f, app, chunks[0]);

    // 始终三栏：分类 | 列表 | 详情
    let main_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(18),
            Constraint::Percentage(40),
            Constraint::Percentage(60),
        ])
        .split(chunks[1]);

    render_sidebar(f, app, main_chunks[0], app.focus_panel == 0);
    render_list(f, app, main_chunks[1], app.focus_panel == 1);
    render_detail(f, app, main_chunks[2], app.focus_panel == 2);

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
        "/ 搜索".to_string()
    } else {
        format!("/{}", app.search_query)
    };
    f.render_widget(Paragraph::new(text).block(block), area);
}

fn render_sidebar(f: &mut Frame, app: &App, area: Rect, focused: bool) {
    let cats = app.category_list();
    let items: Vec<ListItem> = cats
        .iter()
        .enumerate()
        .map(|(i, (name, count))| {
            let selected = app.selected_category.unwrap_or(0) == i;
            let style = if selected {
                Style::default().fg(Color::Black).bg(Color::White).add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            let line = Line::from(vec![
                Span::styled(pad_right(name, 12), style),
                Span::styled(format!("{}", count), Style::default().fg(Color::DarkGray)),
            ]);
            ListItem::new(line)
        })
        .collect();

    let border = if focused { Color::Cyan } else { Color::DarkGray };
    let block = Block::default()
        .borders(Borders::ALL)
        .title("分类")
        .border_style(Style::default().fg(border));
    let list = List::new(items).block(block);
    f.render_widget(list, area);
}

fn render_list(f: &mut Frame, app: &App, area: Rect, focused: bool) {
    let indices = app.filtered_indices();
    let items: Vec<ListItem> = indices
        .iter()
        .enumerate()
        .map(|(list_i, &entry_i)| {
            let entry = &app.entries[entry_i];
            let selected = list_i == app.selected_index;

            let style = if selected {
                Style::default().fg(Color::Black).bg(Color::White).add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };

            let mut spans = vec![
                Span::styled(&entry.title, style),
                Span::styled(format!("  {}", entry.username), Style::default().fg(Color::Gray)),
            ];

            if !entry.category.is_empty() {
                spans.push(Span::styled(format!(" [{}]", entry.category), Style::default().fg(Color::Blue)));
            }
            if entry.favorite {
                spans.push(Span::styled(" ★", Style::default().fg(Color::Yellow)));
            }
            if !entry.totp_secret.is_empty() {
                spans.push(Span::styled(" 2FA", Style::default().fg(Color::Green)));
            }

            ListItem::new(Line::from(spans))
        })
        .collect();

    let title = if app.search_query.is_empty() {
        format!("条目 ({})", indices.len())
    } else {
        format!("搜索 ({}/{})", indices.len(), app.entries.len())
    };

    let border = if focused { Color::Cyan } else { Color::DarkGray };
    let block = Block::default()
        .borders(Borders::ALL)
        .title(title)
        .border_style(Style::default().fg(border));
    let list = List::new(items).block(block).highlight_style(
        Style::default().fg(Color::Black).bg(Color::White).add_modifier(Modifier::BOLD),
    );
    f.render_widget(list, area);
}

fn render_detail(f: &mut Frame, app: &App, area: Rect, focused: bool) {
    let border = if focused { Color::Cyan } else { Color::DarkGray };
    let block = Block::default()
        .borders(Borders::ALL)
        .title("详情")
        .border_style(Style::default().fg(border))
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

        lines.push(Line::from(vec![
            Span::styled("状态:   ", Style::default().fg(Color::Gray)),
            if entry.archived {
                Span::styled("已归档", Style::default().fg(Color::Yellow))
            } else if entry.favorite {
                Span::styled("★ 收藏", Style::default().fg(Color::Yellow))
            } else {
                Span::styled("正常", Style::default().fg(Color::DarkGray))
            },
        ]));

        if !entry.totp_secret.is_empty() {
            match commands::generate_totp(&entry.totp_secret) {
                Ok((code, remaining)) => {
                    lines.push(Line::from(""));
                    lines.push(Line::from(vec![
                        Span::styled("TOTP:   ", Style::default().fg(Color::Gray)),
                        Span::styled(code, Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
                        Span::styled(format!(" ({}s)", remaining), Style::default().fg(Color::DarkGray)),
                    ]));
                }
                Err(_) => {
                    lines.push(Line::from(""));
                    lines.push(Line::from(Span::styled("TOTP:   错误", Style::default().fg(Color::Red))));
                }
            }
        }

        if !entry.note.is_empty() {
            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled("备注:", Style::default().fg(Color::Gray))));
            for line in entry.note.lines() {
                lines.push(Line::from(Span::raw(line.to_string())));
            }
        }

        let paragraph = Paragraph::new(lines).block(block).wrap(Wrap { trim: false });
        f.render_widget(paragraph, area);
    } else {
        f.render_widget(Paragraph::new("选择一个条目查看详情").block(block), area);
    }
}

fn render_status(f: &mut Frame, app: &App, area: Rect) {
    let text = if !app.status_msg.is_empty() {
        app.status_msg.clone()
    } else {
        match app.input_mode {
            InputMode::Normal => {
                "←→ 切换面板 | j/k 导航 | c/u 复制 | f 收藏 | a 归档 | / 搜索 | q 退出".to_string()
            }
            InputMode::Search => "Esc 取消 | Enter 确认".to_string(),
        }
    };

    let style = if app.status_msg.starts_with('✓') || app.status_msg.starts_with('★') || app.status_msg.starts_with('☆') {
        Style::default().fg(Color::Green)
    } else if app.status_msg.starts_with('✗') {
        Style::default().fg(Color::Red)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    f.render_widget(Paragraph::new(text).style(style), area);
}
