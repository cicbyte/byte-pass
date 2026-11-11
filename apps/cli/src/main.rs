//! byte-pass CLI (`bp`) — 本地优先的密码管理器命令行工具

mod shell;
mod tui;

use byte_pass_core::{commands, model, vault};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "bp", version, about = "byte-pass 密码管理器")]
struct Cli {
    /// 指定保险库名称（默认使用注册表中第一个）
    #[arg(short, long, global = true)]
    vault: Option<String>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// 创建新保险库
    Init {
        /// 保险库名称
        #[arg(short, long, default_value = "default")]
        name: String,
        /// 密码提示
        #[arg(long)]
        hint: Option<String>,
    },
    /// 列出所有条目
    List {
        #[arg(short, long)]
        category: Option<String>,
        #[arg(short, long)]
        search: Option<String>,
    },
    /// 获取条目密码
    Get {
        /// 条目 ID 或标题
        query: String,
        /// 复制到剪贴板
        #[arg(short, long)]
        clip: bool,
    },
    /// 新增条目
    Add,
    /// 编辑条目
    Edit {
        /// 条目 ID 或标题
        query: String,
    },
    /// 删除条目（移入回收站）
    Rm {
        /// 条目 ID 或标题
        query: String,
    },
    /// 查看回收站
    Trash,
    /// 从回收站恢复条目
    Restore {
        /// 条目 ID 或标题
        query: String,
    },
    /// 生成随机密码
    Gen {
        #[arg(short, long, default_value = "20")]
        len: usize,
        #[arg(long)]
        no_symbols: bool,
        #[arg(long)]
        no_ambig: bool,
        #[arg(short, long)]
        passphrase: bool,
        #[arg(short, long, default_value = "4")]
        words: usize,
        #[arg(long, default_value = "-")]
        separator: String,
    },
    /// 获取 TOTP 验证码
    Totp {
        /// 条目 ID 或标题
        query: String,
    },
    /// 检查密码是否泄露 (HIBP)
    Check {
        /// 条目 ID 或标题（留空则手动输入密码）
        query: Option<String>,
    },
    /// 启动 TUI 界面
    Tui,
    /// 启动交互式 Shell
    Shell,
    /// 保险库管理
    Vault {
        #[command(subcommand)]
        action: VaultAction,
    },
}

#[derive(Subcommand)]
enum VaultAction {
    /// 列出所有保险库
    List,
    /// 创建新保险库
    Add {
        name: String,
        #[arg(long)]
        hint: Option<String>,
    },
    /// 删除保险库
    Rm {
        name: String,
    },
    /// 导入保险库文件
    Import {
        path: String,
        #[arg(short, long)]
        name: Option<String>,
    },
    /// 设置/查看默认保险库
    Default {
        /// 保险库名称（不传则查看当前默认）
        name: Option<String>,
    },
}

use std::io::IsTerminal;
use std::sync::Mutex;

/// 全局输入队列（测试模式：从 BP_INPUT 环境变量读取）
static INPUT_QUEUE: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn init_input_queue() {
    if let Ok(val) = std::env::var("BP_INPUT") {
        let lines: Vec<String> = val.split('\n').map(|s| s.to_string()).collect();
        if let Ok(mut q) = INPUT_QUEUE.lock() {
            *q = lines;
        }
    }
}

pub(crate) fn read_line(prompt: &str) -> String {
    // 优先从队列读取（测试模式）
    if let Ok(mut q) = INPUT_QUEUE.lock() {
        if !q.is_empty() {
            return q.remove(0);
        }
    }
    // 交互模式
    if std::io::stdin().is_terminal() {
        let mut line = String::new();
        eprint!("{}", prompt);
        std::io::stdin().read_line(&mut line).unwrap_or(0);
        line.trim_end_matches(['\r', '\n']).to_string()
    } else {
        let mut line = String::new();
        std::io::stdin().read_line(&mut line).unwrap_or(0);
        line.trim_end_matches(['\r', '\n']).to_string()
    }
}

pub(crate) fn read_input(prompt: &str, default: Option<&str>) -> String {
    // 优先从队列读取（测试模式）
    if let Ok(mut q) = INPUT_QUEUE.lock() {
        if !q.is_empty() {
            let val = q.remove(0);
            if val.is_empty() {
                return default.unwrap_or("").to_string();
            }
            return val;
        }
    }
    if std::io::stdin().is_terminal() {
        let mut input = dialoguer::Input::new().with_prompt(prompt);
        if let Some(d) = default {
            input = input.default(d.to_string());
        }
        input.interact_text().unwrap_or_default()
    } else {
        read_line(prompt)
    }
}

pub(crate) fn read_confirm(prompt: &str) -> bool {
    // 优先从队列读取（测试模式）
    if let Ok(mut q) = INPUT_QUEUE.lock() {
        if !q.is_empty() {
            let val = q.remove(0);
            return val.trim().to_lowercase() == "y" || val.trim().to_lowercase() == "yes";
        }
    }
    if std::io::stdin().is_terminal() {
        dialoguer::Confirm::new()
            .with_prompt(prompt)
            .default(false)
            .interact()
            .unwrap_or(false)
    } else {
        let line = read_line(prompt);
        line.trim().to_lowercase() == "y" || line.trim().to_lowercase() == "yes"
    }
}

fn read_password(prompt: &str) -> std::io::Result<String> {
    // 优先从队列读取（测试模式）
    if let Ok(mut q) = INPUT_QUEUE.lock() {
        if !q.is_empty() {
            return Ok(q.remove(0));
        }
    }
    if std::io::stdin().is_terminal() {
        rpassword::prompt_password(prompt)
    } else {
        let mut line = String::new();
        std::io::stdin().read_line(&mut line)?;
        Ok(line.trim_end_matches(['\r', '\n']).to_string())
    }
}

fn read_password_with_confirm() -> std::io::Result<String> {
    let pass = read_password("主密码: ")?;
    let confirm = read_password("确认密码: ")?;
    if pass != confirm {
        eprintln!("错误: 两次输入的密码不一致");
        std::process::exit(1);
    }
    if pass.len() < 8 {
        eprintln!("错误: 密码长度至少 8 位");
        std::process::exit(1);
    }
    Ok(pass)
}

fn find_entry<'a>(entries: &'a [model::Entry], query: &str) -> &'a model::Entry {
    find_entry_in(entries, query, false)
}

/// include_deleted: 回收站相关命令（restore）需要命中已删条目
fn find_entry_in<'a>(entries: &'a [model::Entry], query: &str, include_deleted: bool) -> &'a model::Entry {
    let visible = |e: &&model::Entry| include_deleted || !e.deleted;
    if let Some(e) = entries.iter().find(|e| e.id == query && visible(e)) {
        return e;
    }
    let query_lower = query.to_lowercase();
    let matches: Vec<_> = entries
        .iter()
        .filter(|e| visible(e) && e.title.to_lowercase().contains(&query_lower))
        .collect();
    match matches.len() {
        0 => {
            eprintln!("错误: 未找到条目「{}」", query);
            std::process::exit(1);
        }
        1 => matches[0],
        _ => {
            println!("找到多个匹配:");
            for (i, e) in matches.iter().enumerate() {
                println!("  [{}] {} ({})", i + 1, e.title, e.username);
            }
            let idx_str = read_input("选择编号", Some("1"));
            let idx: usize = idx_str.parse().unwrap_or(0);
            if idx == 0 || idx > matches.len() {
                eprintln!("错误: 无效选择");
                std::process::exit(1);
            }
            matches[idx - 1]
        }
    }
}

/// 默认保险库配置文件路径
fn default_vault_path() -> std::path::PathBuf {
    byte_pass_core::vault::vaults_dir().join("default_vault")
}

/// 读取默认保险库名
fn get_default_vault() -> Option<String> {
    let path = default_vault_path();
    if !path.exists() {
        return None;
    }
    std::fs::read_to_string(&path)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// 设置默认保险库
fn set_default_vault(name: &str) -> std::io::Result<()> {
    let path = default_vault_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, name)
}

pub(crate) fn resolve_vault_name(cli_vault: &Option<String>) -> String {
    // 1. CLI --vault 参数优先
    if let Some(name) = cli_vault {
        return name.clone();
    }
    // 2. 默认保险库
    if let Some(name) = get_default_vault() {
        if vault::vault_exists(&name) {
            return name;
        }
    }
    // 3. 注册表第一个
    let vaults = vault::list_vaults();
    if vaults.is_empty() {
        eprintln!("错误: 没有保险库，请先使用 `bp init` 创建");
        std::process::exit(1);
    }
    vaults[0].name.clone()
}

fn unlock(vault_name: &str) -> (model::VaultData, zeroize::Zeroizing<Vec<u8>>, String) {
    if let Ok(hint) = vault::get_hint(vault_name) {
        if !hint.is_empty() {
            println!("提示: {}", hint);
        }
    }
    let password = read_password("主密码: ").unwrap_or_else(|_| {
        eprintln!("错误: 读取密码失败");
        std::process::exit(1);
    });
    match vault::unlock_vault(vault_name, &password) {
        Ok(result) => (result.data, result.master_key, vault_name.to_string()),
        Err(e) => {
            eprintln!("错误: 解锁失败 - {}", e);
            std::process::exit(1);
        }
    }
}

pub(crate) fn save(vault_name: &str, data: &model::VaultData, key: &[u8]) {
    if let Err(e) = vault::save_vault(vault_name, data, key) {
        eprintln!("警告: 保存失败 - {}", e);
    }
}

/// 计算字符串显示宽度（中文/全角 = 2，ASCII = 1）
fn display_width(s: &str) -> usize {
    s.chars().map(|c| {
        if c.is_ascii() { 1 } else { 2 }
    }).sum()
}

/// 按显示宽度截断字符串
pub(crate) fn truncate(s: &str, max_width: usize) -> String {
    let mut w = 0;
    let mut result = String::new();
    for c in s.chars() {
        let cw = if c.is_ascii() { 1 } else { 2 };
        if w + cw > max_width - 3 {
            result.push_str("...");
            return result;
        }
        result.push(c);
        w += cw;
    }
    result
}

/// 按显示宽度左对齐填充
fn pad_right(s: &str, width: usize) -> String {
    let w = display_width(s);
    if w >= width {
        s.to_string()
    } else {
        format!("{}{}", s, " ".repeat(width - w))
    }
}

/// Windows 下设置控制台为 UTF-8 编码
#[cfg(target_os = "windows")]
fn setup_utf8_console() {
    unsafe {
        use windows_sys::Win32::System::Console::{SetConsoleCP, SetConsoleOutputCP};
        SetConsoleCP(65001);
        SetConsoleOutputCP(65001);
    }
}

#[cfg(not(target_os = "windows"))]
fn setup_utf8_console() {}

fn main() {
    setup_utf8_console();
    init_input_queue();
    let cli = Cli::parse();

    let vault_name = cli.vault.clone();

    let result = match cli.command {
        Commands::Init { name, hint } => cmd_init(&name, hint.as_deref()),
        Commands::List { category, search } => cmd_list(&vault_name, category.as_deref(), search.as_deref()),
        Commands::Get { query, clip } => cmd_get(&vault_name, &query, clip),
        Commands::Add => cmd_add(&vault_name),
        Commands::Edit { query } => cmd_edit(&vault_name, &query),
        Commands::Rm { query } => cmd_rm(&vault_name, &query),
        Commands::Trash => cmd_trash(&vault_name),
        Commands::Restore { query } => cmd_restore(&vault_name, &query),
        Commands::Gen {
            len, no_symbols, no_ambig, passphrase, words, separator,
        } => cmd_gen(len, no_symbols, no_ambig, passphrase, words, &separator),
        Commands::Totp { query } => cmd_totp(&vault_name, &query),
        Commands::Check { query } => cmd_check(&vault_name, query.as_deref().unwrap_or("")),
        Commands::Tui => cmd_tui(&vault_name),
        Commands::Shell => shell::cmd_shell(&vault_name),
        Commands::Vault { action } => cmd_vault(action),
    };

    if let Err(e) = result {
        eprintln!("错误: {}", e);
        std::process::exit(1);
    }
}

fn cmd_init(name: &str, hint: Option<&str>) -> Result<(), Box<dyn std::error::Error>> {
    let vaults = vault::list_vaults();
    if vaults.iter().any(|v| v.name == name) {
        return Err(format!("保险库「{}」已存在", name).into());
    }
    println!("创建保险库: {}", name);
    let password = read_password_with_confirm()?;
    vault::create_vault(name, &password, hint.unwrap_or(""))?;
    println!("✓ 保险库「{}」已创建", name);
    Ok(())
}

fn cmd_list(vault_name: &Option<String>, category: Option<&str>, search: Option<&str>) -> Result<(), Box<dyn std::error::Error>> {
    let name = resolve_vault_name(vault_name);
    let (data, _key, _name) = unlock(&name);
    let entries = &data.entries;

    let query = model::SearchQuery {
        keyword: search.unwrap_or_default().to_string(),
        category: category.map(|s| s.to_string()),
        include_archived: false,
    };
    let results = commands::search_entries(&entries, &query);

    if results.is_empty() {
        println!("没有找到条目");
        return Ok(());
    }

    println!("{} {} {} {}", pad_right("ID", 8), pad_right("标题", 20), pad_right("用户名", 25), "分类");
    println!("{}", "-".repeat(70));
    for e in &results {
        println!(
            "{} {} {} {}",
            pad_right(&e.id[..8.min(e.id.len())], 8),
            pad_right(&truncate(&e.title, 18), 20),
            pad_right(&truncate(&e.username, 23), 25),
            e.category
        );
    }
    println!("\n共 {} 条", results.len());
    Ok(())
}

fn cmd_get(vault_name: &Option<String>, query: &str, clip: bool) -> Result<(), Box<dyn std::error::Error>> {
    let name = resolve_vault_name(vault_name);
    let (data, _key, _name) = unlock(&name);
    let entry = find_entry(&data.entries, query);

    if clip {
        commands::copy_to_clipboard(&entry.password)?;
        println!("✓ 密码已复制到剪贴板");
    } else {
        println!("标题:   {}", entry.title);
        println!("用户名: {}", entry.username);
        println!("密码:   {}", entry.password);
        if !entry.url.is_empty() {
            println!("URL:    {}", entry.url);
        }
        if !entry.category.is_empty() {
            println!("分类:   {}", entry.category);
        }
        if !entry.tags.is_empty() {
            println!("标签:   {}", entry.tags.join(", "));
        }
        if !entry.note.is_empty() {
            println!("备注:   {}", entry.note);
        }
    }
    Ok(())
}

fn cmd_add(vault_name: &Option<String>) -> Result<(), Box<dyn std::error::Error>> {
    let name = resolve_vault_name(vault_name);
    let (mut data, key, vname) = unlock(&name);

    println!("--- 新增条目 ---");
    let title = read_input("标题", None);
    let username = read_input("用户名", Some(""));
    let password = read_password("密码 (留空自动生成): ")?;
    let password = if password.is_empty() {
        let gen = commands::generate_password(&model::PasswordOptions::default());
        println!("已生成: {}", gen);
        gen
    } else {
        password
    };
    let url = read_input("URL", Some(""));
    let category = read_input("分类", Some(""));
    let note = read_input("备注", Some(""));

    let input = model::EntryInput {
        title, username, password, url, note,
        totp_secret: String::new(),
        category,
        tags: vec![],
        favorite: false,
    };
    commands::validate_entry_input(&input)?;
    let id = commands::add_entry(&mut data.entries, input)?;
    save(&vname, &data, &key);
    println!("✓ 条目已创建 (ID: {})", id);
    Ok(())
}

fn cmd_edit(vault_name: &Option<String>, query: &str) -> Result<(), Box<dyn std::error::Error>> {
    let name = resolve_vault_name(vault_name);
    let (mut data, key, vname) = unlock(&name);
    let entry = find_entry(&data.entries, query).clone();

    println!("--- 编辑: {} ---", entry.title);
    println!("(留空保持原值)");

    let title = read_input("标题", Some(&entry.title));
    let username = read_input("用户名", Some(&entry.username));
    let password = read_password(&format!("密码 [{}]: ", if entry.password.len() > 2 { format!("{}***", &entry.password[..2]) } else { "***".to_string() }))?;
    let password = if password.is_empty() { entry.password.clone() } else { password };
    let url = read_input("URL", Some(&entry.url));
    let category = read_input("分类", Some(&entry.category));
    let note = read_input("备注", Some(&entry.note));

    let input = model::EntryInput {
        title, username, password, url, note,
        totp_secret: entry.totp_secret.clone(),
        category,
        tags: entry.tags.clone(),
        favorite: entry.favorite,
    };
    commands::validate_entry_input(&input)?;
    commands::update_entry(&mut data.entries, &entry.id, input)?;
    save(&vname, &data, &key);
    println!("✓ 条目已更新");
    Ok(())
}

fn cmd_rm(vault_name: &Option<String>, query: &str) -> Result<(), Box<dyn std::error::Error>> {
    let name = resolve_vault_name(vault_name);
    let (mut data, key, vname) = unlock(&name);
    let entry = find_entry(&data.entries, query);

    let confirm = read_confirm(&format!("将「{}」移入回收站? (y/n)", entry.title));
    if !confirm {
        println!("已取消");
        return Ok(());
    }

    let id = entry.id.clone();
    commands::delete_entry(&mut data.entries, &id)?;
    save(&vname, &data, &key);
    println!("✓ 已移入回收站（bp trash 查看 / bp restore 恢复）");
    Ok(())
}

fn cmd_trash(vault_name: &Option<String>) -> Result<(), Box<dyn std::error::Error>> {
    let name = resolve_vault_name(vault_name);
    let (data, _key, _vname) = unlock(&name);

    let trashed = commands::list_trash(&data.entries);
    if trashed.is_empty() {
        println!("回收站为空");
        return Ok(());
    }
    println!("回收站（{} 条，删除时间倒序）：", trashed.len());
    for (i, e) in trashed.iter().enumerate() {
        let when = e
            .deleted_at
            .map(|ts| chrono::DateTime::from_timestamp(ts, 0)
                .map(|d| d.format("%Y-%m-%d %H:%M").to_string())
                .unwrap_or_default())
            .unwrap_or_else(|| "-".to_string());
        println!("{:<4} {:<24} {:<10} {}", i + 1, truncate(&e.title, 22), &e.id[..8.min(e.id.len())], when);
    }
    println!("
恢复: bp restore <标题>   （彻底删除请在桌面端回收站页面操作）");
    Ok(())
}

fn cmd_restore(vault_name: &Option<String>, query: &str) -> Result<(), Box<dyn std::error::Error>> {
    let name = resolve_vault_name(vault_name);
    let (mut data, key, vname) = unlock(&name);
    let (id, title) = {
        let entry = find_entry_in(&data.entries, query, true);
        (entry.id.clone(), entry.title.clone())
    };

    commands::restore_entry(&mut data.entries, &id)?;
    save(&vname, &data, &key);
    println!("✓ 已恢复「{}」", title);
    Ok(())
}

fn cmd_gen(
    len: usize, no_symbols: bool, no_ambig: bool,
    passphrase: bool, words: usize, separator: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    if passphrase {
        println!("{}", commands::generate_passphrase(words, separator));
    } else {
        let options = model::PasswordOptions {
            length: len,
            use_lowercase: true, use_uppercase: true,
            use_digits: true, use_symbols: !no_symbols,
            exclude_ambiguous: no_ambig,
        };
        println!("{}", commands::generate_password(&options));
    }
    Ok(())
}

fn cmd_totp(vault_name: &Option<String>, query: &str) -> Result<(), Box<dyn std::error::Error>> {
    let name = resolve_vault_name(vault_name);
    let (data, _key, _name) = unlock(&name);
    let entry = find_entry(&data.entries, query);

    if entry.totp_secret.is_empty() {
        return Err("该条目没有 TOTP secret".into());
    }
    let (code, remaining) = commands::generate_totp(&entry.totp_secret)?;
    println!("TOTP: {} ({}s)", code, remaining);
    Ok(())
}

fn cmd_check(vault_name: &Option<String>, query: &str) -> Result<(), Box<dyn std::error::Error>> {
    let password = if !query.is_empty() {
        // 从保险库条目中读取密码
        let name = resolve_vault_name(vault_name);
        let (data, _key, _name) = unlock(&name);
        let entry = find_entry(&data.entries, query);
        entry.password.clone()
    } else {
        read_password("输入密码: ")?
    };
    let rt = tokio::runtime::Runtime::new()?;
    let (leaked, count) = rt.block_on(commands::check_password_leaked(&password))?;
    if leaked {
        println!("⚠ 该密码已在 {} 次数据泄露中出现", count);
    } else {
        println!("✓ 该密码未在已知数据泄露中出现");
    }
    Ok(())
}

fn cmd_tui(vault_name: &Option<String>) -> Result<(), Box<dyn std::error::Error>> {
    let name = resolve_vault_name(vault_name);
    if let Ok(hint) = vault::get_hint(&name) {
        if !hint.is_empty() {
            println!("提示: {}", hint);
        }
    }
    let password = read_password("主密码: ")?;
    let result = vault::unlock_vault(&name, &password)?;
    tui::run(result.data, result.master_key, name)?;
    Ok(())
}

fn cmd_vault(action: VaultAction) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        VaultAction::List => {
            let vaults = vault::list_vaults();
            if vaults.is_empty() {
                println!("没有保险库，使用 `bp vault add <name>` 创建");
                return Ok(());
            }
            let default = get_default_vault();
            println!("{:<20} {:<25} {}  {}", "名称", "文件", "创建时间", "默认");
            println!("{}", "-".repeat(70));
            for v in &vaults {
                let dt = chrono::DateTime::from_timestamp(v.created_at, 0)
                    .map(|d| d.format("%Y-%m-%d %H:%M").to_string())
                    .unwrap_or_default();
                let mark = if default.as_deref() == Some(v.name.as_str()) { "✓" } else { "" };
                println!("{:<20} {:<25} {}  {}", v.name, v.file, dt, mark);
            }
            Ok(())
        }
        VaultAction::Add { name, hint } => cmd_init(&name, hint.as_deref()),
        VaultAction::Rm { name } => {
            let confirm = read_confirm(&format!("确定删除保险库「{}」? 不可恢复! (y/n)", name));
            if !confirm {
                println!("已取消");
                return Ok(());
            }
            vault::delete_vault(&name)?;
            // 如果删除的是默认保险库，清除默认
            if get_default_vault().as_deref() == Some(name.as_str()) {
                let _ = std::fs::remove_file(default_vault_path());
            }
            println!("✓ 保险库「{}」已删除", name);
            Ok(())
        }
        VaultAction::Import { path, name } => {
            let name = name.unwrap_or_else(|| {
                std::path::Path::new(&path)
                    .file_stem().and_then(|s| s.to_str())
                    .unwrap_or("imported").to_string()
            });
            vault::import_vault(&path, &name)?;
            println!("✓ 保险库「{}」已导入", name);
            Ok(())
        }
        VaultAction::Default { name } => {
            match name {
                Some(n) => {
                    // 设置默认保险库
                    if !vault::vault_exists(&n) {
                        eprintln!("错误: 保险库「{}」不存在", n);
                        std::process::exit(1);
                    }
                    set_default_vault(&n)?;
                    println!("✓ 默认保险库已设为「{}」", n);
                }
                None => {
                    // 查看当前默认
                    match get_default_vault() {
                        Some(n) => println!("当前默认保险库: {}", n),
                        None => println!("未设置默认保险库（使用注册表第一个）"),
                    }
                }
            }
            Ok(())
        }
    }
}
