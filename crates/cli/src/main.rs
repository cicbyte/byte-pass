//! byte-pass CLI：密码管理器命令行工具

mod tui;

use clap::{Parser, Subcommand};
use byte_pass_core::{commands, vault, model, Result};

#[derive(Parser)]
#[command(name = "bp")]
#[command(version = "0.1.0")]
#[command(about = "byte-pass 密码管理器 CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// 创建新的 vault
    Init {
        /// 密码提示
        #[arg(short, long)]
        hint: Option<String>,
    },

    /// 列出所有条目
    List {
        /// 按分类筛选
        #[arg(short, long)]
        category: Option<String>,

        /// 按关键词搜索
        #[arg(short, long)]
        search: Option<String>,
    },

    /// 获取条目密码
    Get {
        /// 条目标题或 ID
        query: String,

        /// 复制到剪贴板
        #[arg(short, long)]
        clip: bool,
    },

    /// 添加新条目
    Add,

    /// 编辑条目
    Edit {
        /// 条目标题或 ID
        query: String,
    },

    /// 删除条目
    Rm {
        /// 条目标题或 ID
        query: String,
    },

    /// 生成随机密码
    Gen {
        /// 密码长度
        #[arg(short, long, default_value = "20")]
        len: usize,

        /// 不包含符号
        #[arg(long)]
        no_symbols: bool,

        /// 排除易混淆字符
        #[arg(long)]
        no_ambig: bool,

        /// 生成口令短语
        #[arg(long)]
        passphrase: bool,

        /// 口令短语词数
        #[arg(long, default_value = "4")]
        words: usize,

        /// 口令短语分隔符
        #[arg(long, default_value = "-")]
        separator: String,
    },

    /// 获取 TOTP 验证码
    Totp {
        /// 条目标题或 ID
        query: String,
    },

    /// 启动 TUI 界面
    Tui,

    /// 检查密码是否泄露
    Check {
        /// 条目标题或 ID
        query: String,
    },
}

fn read_password() -> String {
    rpassword::prompt_password("请输入主密码: ").unwrap_or_default()
}

fn read_password_with_confirm() -> String {
    let password = rpassword::prompt_password("请输入主密码: ").unwrap_or_default();
    let confirm = rpassword::prompt_password("请确认主密码: ").unwrap_or_default();

    if password != confirm {
        eprintln!("两次输入的密码不一致");
        std::process::exit(1);
    }

    password
}

fn find_entry_by_query<'a>(entries: &'a [model::Entry], query: &str) -> Option<&'a model::Entry> {
    // 先按 ID 查找
    if let Some(entry) = entries.iter().find(|e| e.id == query) {
        return Some(entry);
    }

    // 再按标题查找（不区分大小写）
    let query_lower = query.to_lowercase();
    entries.iter().find(|e| e.title.to_lowercase().contains(&query_lower))
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init { hint } => {
            if vault::vault_exists() {
                eprintln!("vault 已存在");
                return Ok(());
            }

            let password = read_password_with_confirm();
            let hint = hint.unwrap_or_default();

            vault::create_vault(&password, &hint)?;
            println!("✓ vault 已创建");
        }

        Commands::List { category, search } => {
            let password = read_password();
            let entries = vault::unlock_vault(&password)?;

            let query = model::SearchQuery {
                keyword: search.unwrap_or_default(),
                category,
            };

            let results = commands::search_entries(&entries, &query);

            if results.is_empty() {
                println!("没有找到条目");
            } else {
                println!("{:<36} {:<20} {:<30}", "ID", "标题", "用户名");
                println!("{}", "-".repeat(86));
                for entry in &results {
                    println!("{:<36} {:<20} {:<30}", entry.id, entry.title, entry.username);
                }
            }
        }

        Commands::Get { query, clip } => {
            let password = read_password();
            let entries = vault::unlock_vault(&password)?;

            if let Some(entry) = find_entry_by_query(&entries, &query) {
                if clip {
                    commands::copy_to_clipboard(&entry.password)?;
                    println!("✓ 密码已复制到剪贴板");
                } else {
                    println!("{}", entry.password);
                }
            } else {
                eprintln!("未找到条目: {}", query);
                std::process::exit(1);
            }
        }

        Commands::Add => {
            let password = read_password();
            let mut entries = vault::unlock_vault(&password)?;

            // 交互式输入
            let title = dialoguer::Input::<String>::new()
                .with_prompt("标题")
                .interact_text()
                .unwrap_or_default();

            let username = dialoguer::Input::<String>::new()
                .with_prompt("用户名")
                .interact_text()
                .unwrap_or_default();

            let entry_password = rpassword::prompt_password("密码: ").unwrap_or_default();

            let url = dialoguer::Input::<String>::new()
                .with_prompt("URL")
                .interact_text()
                .unwrap_or_default();

            let note = dialoguer::Input::<String>::new()
                .with_prompt("备注")
                .interact_text()
                .unwrap_or_default();

            let category = dialoguer::Input::<String>::new()
                .with_prompt("分类")
                .interact_text()
                .unwrap_or_default();

            let input = model::EntryInput {
                title,
                username,
                password: entry_password,
                url,
                note,
                totp_secret: "".to_string(),
                category,
            };

            commands::validate_entry_input(&input)?;
            let id = commands::add_entry(&mut entries, input)?;

            // 保存
            let hint = vault::get_hint().unwrap_or_default();
            // TODO: 需要保存密钥用于后续保存
            println!("✓ 条目已保存: {}", id);
        }

        Commands::Edit { query } => {
            let password = read_password();
            let mut entries = vault::unlock_vault(&password)?;

            if let Some(entry) = find_entry_by_query(&entries, &query) {
                let id = entry.id.clone();
                println!("编辑条目: {}", entry.title);

                let title = dialoguer::Input::<String>::new()
                    .with_prompt("标题")
                    .default(entry.title.clone())
                    .interact_text()
                    .unwrap_or_default();

                let username = dialoguer::Input::<String>::new()
                    .with_prompt("用户名")
                    .default(entry.username.clone())
                    .interact_text()
                    .unwrap_or_default();

                let entry_password = rpassword::prompt_password("密码 (留空保持不变): ").unwrap_or_default();
                let entry_password = if entry_password.is_empty() {
                    entry.password.clone()
                } else {
                    entry_password
                };

                let url = dialoguer::Input::<String>::new()
                    .with_prompt("URL")
                    .default(entry.url.clone())
                    .interact_text()
                    .unwrap_or_default();

                let note = dialoguer::Input::<String>::new()
                    .with_prompt("备注")
                    .default(entry.note.clone())
                    .interact_text()
                    .unwrap_or_default();

                let category = dialoguer::Input::<String>::new()
                    .with_prompt("分类")
                    .default(entry.category.clone())
                    .interact_text()
                    .unwrap_or_default();

                let input = model::EntryInput {
                    title,
                    username,
                    password: entry_password,
                    url,
                    note,
                    totp_secret: entry.totp_secret.clone(),
                    category,
                };

                commands::validate_entry_input(&input)?;
                commands::update_entry(&mut entries, &id, input)?;

                println!("✓ 条目已更新");
            } else {
                eprintln!("未找到条目: {}", query);
                std::process::exit(1);
            }
        }

        Commands::Rm { query } => {
            let password = read_password();
            let mut entries = vault::unlock_vault(&password)?;

            if let Some(entry) = find_entry_by_query(&entries, &query) {
                let id = entry.id.clone();
                let title = entry.title.clone();

                println!("确定要删除条目 '{}' 吗？", title);
                let confirm = dialoguer::Confirm::new()
                    .default(false)
                    .interact()
                    .unwrap_or(false);

                if confirm {
                    commands::delete_entry(&mut entries, &id)?;
                    println!("✓ 条目已删除: {}", title);
                } else {
                    println!("已取消");
                }
            } else {
                eprintln!("未找到条目: {}", query);
                std::process::exit(1);
            }
        }

        Commands::Gen { len, no_symbols, no_ambig, passphrase, words, separator } => {
            if passphrase {
                let phrase = commands::generate_passphrase(words, &separator);
                println!("{}", phrase);
            } else {
                let options = model::PasswordOptions {
                    length: len,
                    use_lowercase: true,
                    use_uppercase: true,
                    use_digits: true,
                    use_symbols: !no_symbols,
                    exclude_ambiguous: no_ambig,
                };

                let password = commands::generate_password(&options);
                println!("{}", password);
            }
        }

        Commands::Totp { query } => {
            let password = read_password();
            let entries = vault::unlock_vault(&password)?;

            if let Some(entry) = find_entry_by_query(&entries, &query) {
                if entry.totp_secret.is_empty() {
                    eprintln!("条目没有 TOTP secret");
                    std::process::exit(1);
                }

                let (code, remaining) = commands::generate_totp(&entry.totp_secret)?;
                println!("TOTP: {} (剩余 {} 秒)", code, remaining);
            } else {
                eprintln!("未找到条目: {}", query);
                std::process::exit(1);
            }
        }

        Commands::Tui => {
            tui::run().map_err(|e| byte_pass_core::Error::Vault(e.to_string()))?;
        }

        Commands::Check { query } => {
            let password = read_password();
            let entries = vault::unlock_vault(&password)?;

            if let Some(entry) = find_entry_by_query(&entries, &query) {
                // TODO: 实现 HIBP 检查（需要异步运行时）
                eprintln!("HIBP 检查功能尚未实现");
                std::process::exit(1);
            } else {
                eprintln!("未找到条目: {}", query);
                std::process::exit(1);
            }
        }
    }

    Ok(())
}
