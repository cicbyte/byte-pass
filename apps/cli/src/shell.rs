//! 交互式 Shell 模式
//!
//! 进入后输入一次密码，之后通过命令操作，无需重复输入。
//!
//! 用法：`bp shell` 或 `bp shell --vault work`
//!
//! 命令：
//!   list [分类]        列出条目
//!   get <标题>         查看条目详情
//!   copy <标题> [user|pass]  复制到剪贴板
//!   add                新增条目（交互式）
//!   rm <标题>          删除条目
//!   fav <标题>         切换收藏
//!   archive <标题>     切换归档
//!   search <关键词>    搜索条目
//!   categories         列出分类
//!   tags               列出标签
//!   gen [长度]         生成密码
//!   totp <标题>        获取 TOTP 验证码
//!   help               显示帮助
//!   exit / quit        退出

use byte_pass_core::{commands, model, vault};
use std::io::Write;

use super::{read_input, read_confirm, resolve_vault_name, save, truncate};

/// 计算字符串显示宽度（中文/全角 = 2，ASCII = 1）
fn display_width(s: &str) -> usize {
    s.chars().map(|c| if c.is_ascii() { 1 } else { 2 }).sum()
}

/// 按显示宽度左对齐填充
fn pad_right(s: &str, width: usize) -> String {
    let w = display_width(s);
    if w >= width { s.to_string() } else { format!("{}{}", s, " ".repeat(width - w)) }
}

pub fn cmd_shell(vault_name: &Option<String>) -> Result<(), Box<dyn std::error::Error>> {
    let name = resolve_vault_name(vault_name);

    // 解锁
    if let Ok(hint) = vault::get_hint(&name) {
        if !hint.is_empty() {
            println!("提示: {}", hint);
        }
    }

    // 使用 read_password（终端用 rpassword，管道用 stdin）
    let password = super::read_password("主密码: ").unwrap_or_else(|_| {
        eprintln!("错误: 读取密码失败");
        std::process::exit(1);
    });


    let result = vault::unlock_vault(&name, &password);
    let (mut data, mut key, vname) = match result {
        Ok(r) => (r.data, r.master_key, name.clone()),
        Err(e) => {
            eprintln!("错误: 解锁失败 - {}", e);
            std::process::exit(1);
        }
    };

    println!("✓ 已解锁「{}」，输入 help 查看命令", vname);
    println!(); // 空行分隔

    // 自动锁定：与桌面端共用 config.auto_lock_minutes（0 = 关闭）。
    // REPL 的 stdin 读取是阻塞的，无法在等待输入时精确计时，
    // 因此采用"命令执行前检查"：任何命令都会先过闲置检查，超时即清除
    // 内存中的密钥与数据并要求重新解锁——离开期间无人能执行命令。
    let lock_timeout = std::time::Duration::from_secs(
        vault::load_config().auto_lock_minutes as u64 * 60,
    );
    let mut last_activity = std::time::Instant::now();

    // REPL — 使用 BufRead 确保行缓冲
    let stdin = std::io::stdin();
    let mut reader = std::io::BufReader::new(stdin);
    loop {
        print!("{}> ", vname);
        std::io::stdout().flush().ok();
        let mut line = String::new();
        match std::io::BufRead::read_line(&mut reader, &mut line) {
            Ok(0) => break, // EOF
            Ok(_) => {}
            Err(_) => break,
        }
        let input = line.trim();
        if input.is_empty() {
            continue;
        }

        // 闲置超时 → 清除密钥与数据，重新解锁（exit 除外，允许直接退出）
        if !lock_timeout.is_zero()
            && last_activity.elapsed() > lock_timeout
            && input != "exit" && input != "quit" && input != "q"
        {
            println!("⏱ 闲置超过 {} 分钟，已自动锁定", lock_timeout.as_secs() / 60);
            data = model::VaultData {
                entries: Vec::new(),
                categories: Vec::new(),
                tags: Vec::new(),
                common_fields: Vec::new(),
            };
            key = zeroize::Zeroizing::new(Vec::new());
            match super::read_password("重新输入主密码: ") {
                Ok(pw) => match vault::unlock_vault(&vname, &pw) {
                    Ok(r) => {
                        data = r.data;
                        key = r.master_key;
                        println!("✓ 已重新解锁");
                    }
                    Err(e) => {
                        println!("错误: 解锁失败 - {}（本次输入已忽略，可再次输入命令重试）", e);
                        last_activity = std::time::Instant::now();
                        continue;
                    }
                },
                Err(_) => {
                    println!("错误: 读取密码失败");
                    last_activity = std::time::Instant::now();
                    continue;
                }
            }
        }
        last_activity = std::time::Instant::now();

        let parts: Vec<&str> = input.splitn(3, ' ').collect();
        let cmd = parts[0].to_lowercase();
        let arg1 = parts.get(1).copied();
        let arg2 = parts.get(2).copied();

        match cmd.as_str() {
            "exit" | "quit" | "q" => {
                println!("再见！");
                break;
            }
            "help" | "h" | "?" => {
                print_help();
            }
            "list" | "ls" => {
                cmd_list(&data, arg1);
            }
            "get" | "g" => {
                if let Some(query) = arg1 {
                    cmd_get(&data, query);
                } else {
                    println!("用法: get <标题>");
                }
            }
            "copy" | "cp" => {
                if let Some(query) = arg1 {
                    let field = arg2.unwrap_or("pass");
                    cmd_copy(&data, query, field);
                } else {
                    println!("用法: copy <标题> [user|pass]");
                }
            }
            "add" | "a" => {
                cmd_add(&mut data, &key, &vname);
            }
            "rm" | "del" => {
                if let Some(query) = arg1 {
                    cmd_rm(&mut data, &key, &vname, query);
                } else {
                    println!("用法: rm <标题>");
                }
            }
            "edit" | "e" => {
                if let Some(query) = arg1 {
                    cmd_edit(&mut data, &key, &vname, query);
                } else {
                    println!("用法: edit <标题>");
                }
            }
            "fav" | "favorite" => {
                if let Some(query) = arg1 {
                    cmd_fav(&mut data, &key, &vname, query);
                } else {
                    println!("用法: fav <标题>");
                }
            }
            "archive" | "ar" => {
                if let Some(query) = arg1 {
                    cmd_archive(&mut data, &key, &vname, query);
                } else {
                    println!("用法: archive <标题>");
                }
            }
            "search" | "s" => {
                let keyword = arg1.unwrap_or("");
                cmd_search(&data, keyword);
            }
            "categories" | "cats" => {
                cmd_categories(&data);
            }
            "tags" => {
                cmd_tags(&data);
            }
            "gen" | "generate" => {
                let len = arg1.and_then(|s| s.parse().ok()).unwrap_or(20);
                cmd_gen(len);
            }
            "totp" | "t" => {
                if let Some(query) = arg1 {
                    cmd_totp(&data, query);
                } else {
                    println!("用法: totp <标题>");
                }
            }
            _ => {
                println!("未知命令: {}（输入 help 查看帮助）", cmd);
            }
        }
    }

    Ok(())
}

fn print_help() {
    println!(
        r#"可用命令（<名称或ID> 支持条目标题或 ID）:
  list [分类]             列出条目
  get <名称或ID>          查看条目详情
  copy <名称或ID> [user|pass]  复制用户名或密码
  add                     新增条目（交互式）
  rm <名称或ID>           删除条目（需确认）
  edit <名称或ID>         编辑条目
  fav <名称或ID>          切换收藏状态
  archive <名称或ID>      切换归档状态
  search <关键词>         搜索条目
  categories              列出所有分类
  tags                    列出所有标签
  gen [长度]              生成随机密码
  totp <名称或ID>         生成 TOTP 验证码
  help                    显示此帮助
  exit                    退出"#
    );
}

fn cmd_list(data: &model::VaultData, category: Option<&str>) {
    let entries: Vec<&model::Entry> = data
        .entries
        .iter()
        .filter(|e| {
            if e.archived {
                return false;
            }
            if let Some(cat) = category {
                if cat != "all" && e.category != cat {
                    return false;
                }
            }
            true
        })
        .collect();

    if entries.is_empty() {
        println!("没有条目");
        return;
    }

    println!("{} {} {} {} {}", pad_right("ID", 8), pad_right("标题", 20), pad_right("用户名", 25), pad_right("分类", 12), "");
    println!("{}", "-".repeat(75));
    for e in &entries {
        let fav = if e.favorite { "★" } else { "" };
        println!(
            "{} {} {} {} {}",
            pad_right(&e.id[..8.min(e.id.len())], 8),
            pad_right(&truncate(&e.title, 18), 20),
            pad_right(&truncate(&e.username, 23), 25),
            pad_right(&truncate(&e.category, 10), 12),
            fav
        );
    }
    println!("\n共 {} 条", entries.len());
}

fn cmd_get(data: &model::VaultData, query: &str) {
    if let Some(entry) = find_entry(&data.entries, query) {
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
        if entry.favorite {
            println!("收藏:   ★");
        }
        if entry.archived {
            println!("状态:   已归档");
        }
    }
}

fn cmd_copy(data: &model::VaultData, query: &str, field: &str) {
    if let Some(entry) = find_entry(&data.entries, query) {
        let text = match field {
            "user" | "u" => &entry.username,
            _ => &entry.password,
        };
        match commands::copy_to_clipboard(text) {
            Ok(_) => println!("✓ 已复制: {} ({})", entry.title, field),
            Err(e) => println!("✗ 复制失败: {}", e),
        }
    }
}

fn cmd_add(data: &mut model::VaultData, key: &[u8], vname: &str) {
    println!("--- 新增条目 ---");
    let title = read_input("标题", None);
    if title.is_empty() {
        println!("已取消");
        return;
    }
    let username = read_input("用户名", Some(""));
    print!("密码 (留空自动生成): ");
    std::io::stdout().flush().ok();
    let mut pw_input = String::new();
    std::io::stdin().read_line(&mut pw_input).unwrap_or(0);
    let password = pw_input.trim_end_matches(['\r', '\n']).to_string();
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
    match commands::validate_entry_input(&input) {
        Ok(_) => match commands::add_entry(&mut data.entries, input) {
            Ok(id) => {
                save(vname, data, key);
                println!("✓ 条目已创建 (ID: {})", id);
            }
            Err(e) => println!("✗ 创建失败: {}", e),
        },
        Err(e) => println!("✗ 验证失败: {}", e),
    }
}

fn cmd_rm(data: &mut model::VaultData, key: &[u8], vname: &str, query: &str) {
    if let Some(entry) = find_entry(&data.entries, query) {
        let title = entry.title.clone();
        let id = entry.id.clone();
        let confirm = read_confirm(&format!("确定删除「{}」?", title));
        if !confirm {
            println!("已取消");
            return;
        }
        match commands::delete_entry(&mut data.entries, &id) {
            Ok(_) => {
                save(vname, data, key);
                println!("✓ 已删除: {}", title);
            }
            Err(e) => println!("✗ 删除失败: {}", e),
        }
    }
}

fn cmd_edit(data: &mut model::VaultData, key: &[u8], vname: &str, query: &str) {
    if let Some(entry) = find_entry(&data.entries, query) {
        let entry = entry.clone();
        println!("--- 编辑: {} ---", entry.title);
        println!("(留空保持原值)");

        let title = read_input("标题", Some(&entry.title));
        let username = read_input("用户名", Some(&entry.username));
        print!(
            "密码 [{}]: ",
            if entry.password.len() > 2 {
                format!("{}***", &entry.password[..2])
            } else {
                "***".to_string()
            }
        );
        std::io::stdout().flush().ok();
        let mut pw_input = String::new();
        std::io::stdin().read_line(&mut pw_input).unwrap_or(0);
        let password = pw_input.trim_end_matches(['\r', '\n']).to_string();
        let password = if password.is_empty() {
            entry.password.clone()
        } else {
            password
        };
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
        match commands::validate_entry_input(&input) {
            Ok(_) => match commands::update_entry(&mut data.entries, &entry.id, input) {
                Ok(_) => {
                    save(vname, data, key);
                    println!("✓ 条目已更新");
                }
                Err(e) => println!("✗ 更新失败: {}", e),
            },
            Err(e) => println!("✗ 验证失败: {}", e),
        }
    }
}

fn cmd_fav(data: &mut model::VaultData, key: &[u8], vname: &str, query: &str) {
    if let Some(entry) = find_entry(&data.entries, query) {
        let id = entry.id.clone();
        let title = entry.title.clone();
        match commands::toggle_favorite(&mut data.entries, &id) {
            Ok(fav) => {
                save(vname, data, key);
                if fav {
                    println!("★ 已收藏: {}", title);
                } else {
                    println!("☆ 已取消收藏: {}", title);
                }
            }
            Err(e) => println!("✗ 操作失败: {}", e),
        }
    }
}

fn cmd_archive(data: &mut model::VaultData, key: &[u8], vname: &str, query: &str) {
    if let Some(entry) = find_entry(&data.entries, query) {
        let id = entry.id.clone();
        let title = entry.title.clone();
        match commands::toggle_archive(&mut data.entries, &id) {
            Ok(archived) => {
                save(vname, data, key);
                if archived {
                    println!("✓ 已归档: {}", title);
                } else {
                    println!("✓ 已取消归档: {}", title);
                }
            }
            Err(e) => println!("✗ 操作失败: {}", e),
        }
    }
}

fn cmd_search(data: &model::VaultData, keyword: &str) {
    let query = model::SearchQuery {
        keyword: keyword.to_string(),
        category: None,
        include_archived: false,
    };
    let results = commands::search_entries(&data.entries, &query);
    if results.is_empty() {
        println!("没有匹配的条目");
        return;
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
}

fn cmd_categories(data: &model::VaultData) {
    let cats = commands::get_all_categories(&data.categories, &data.entries);
    if cats.is_empty() {
        println!("没有分类");
        return;
    }
    for cat in &cats {
        let count = data.entries.iter().filter(|e| !e.archived && e.category == *cat).count();
        println!("  {} ({})", cat, count);
    }
}

fn cmd_tags(data: &model::VaultData) {
    let tags = commands::get_all_tags(&data.tags, &data.entries);
    if tags.is_empty() {
        println!("没有标签");
        return;
    }
    for tag in &tags {
        let count = data.entries.iter().filter(|e| !e.archived && e.tags.contains(tag)).count();
        println!("  {} ({})", tag, count);
    }
}

fn cmd_gen(len: usize) {
    let options = model::PasswordOptions {
        length: len.max(8).min(128),
        use_lowercase: true,
        use_uppercase: true,
        use_digits: true,
        use_symbols: true,
        exclude_ambiguous: false,
    };
    println!("{}", commands::generate_password(&options));
}

fn cmd_totp(data: &model::VaultData, query: &str) {
    if let Some(entry) = find_entry(&data.entries, query) {
        if entry.totp_secret.is_empty() {
            println!("该条目没有 TOTP secret");
            return;
        }
        match commands::generate_totp(&entry.totp_secret) {
            Ok((code, remaining)) => println!("TOTP: {} ({}s)", code, remaining),
            Err(e) => println!("✗ TOTP 错误: {}", e),
        }
    }
}

fn find_entry<'a>(entries: &'a [model::Entry], query: &str) -> Option<&'a model::Entry> {
    // 先精确匹配 ID
    if let Some(e) = entries.iter().find(|e| e.id == query) {
        return Some(e);
    }
    // 再模糊匹配标题
    let query_lower = query.to_lowercase();
    let matches: Vec<&model::Entry> = entries
        .iter()
        .filter(|e| e.title.to_lowercase().contains(&query_lower))
        .collect();

    match matches.len() {
        0 => {
            println!("未找到条目「{}」", query);
            None
        }
        1 => Some(matches[0]),
        _ => {
            println!("找到多个匹配:");
            for (i, e) in matches.iter().enumerate() {
                println!("  [{}] {} ({})", i + 1, e.title, e.username);
            }
            let idx_str = read_input("选择编号", Some("1"));
            let idx: usize = idx_str.parse().unwrap_or(0);
            if idx == 0 || idx > matches.len() {
                println!("无效选择");
                None
            } else {
                Some(matches[idx - 1])
            }
        }
    }
}
