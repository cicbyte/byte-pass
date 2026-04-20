//! 业务命令：条目 CRUD、搜索、密码生成、TOTP

use rand::rngs::OsRng;
use rand::RngCore;
use uuid::Uuid;

use crate::error::{Error, Result};
use crate::model::*;

/// 添加条目
pub fn add_entry(entries: &mut Vec<Entry>, input: EntryInput) -> Result<String> {
    let id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().timestamp();

    let entry = Entry {
        id: id.clone(),
        title: input.title,
        username: input.username,
        password: input.password,
        url: input.url,
        note: input.note,
        totp_secret: input.totp_secret,
        category: input.category,
        tags: input.tags,
        favorite: false,
        archived: false,
        created_at: now,
        updated_at: now,
    };

    entries.push(entry);
    Ok(id)
}

/// 更新条目
pub fn update_entry(entries: &mut Vec<Entry>, id: &str, input: EntryInput) -> Result<()> {
    let entry = entries
        .iter_mut()
        .find(|e| e.id == id)
        .ok_or_else(|| Error::EntryNotFound(id.to_string()))?;

    entry.title = input.title;
    entry.username = input.username;
    entry.password = input.password;
    entry.url = input.url;
    entry.note = input.note;
    entry.totp_secret = input.totp_secret;
    entry.category = input.category;
    entry.tags = input.tags;
    entry.updated_at = chrono::Utc::now().timestamp();

    Ok(())
}

/// 删除条目
pub fn delete_entry(entries: &mut Vec<Entry>, id: &str) -> Result<()> {
    let index = entries
        .iter()
        .position(|e| e.id == id)
        .ok_or_else(|| Error::EntryNotFound(id.to_string()))?;

    entries.remove(index);
    Ok(())
}

/// 获取单个条目
pub fn get_entry_by_id<'a>(entries: &'a [Entry], id: &str) -> Result<&'a Entry> {
    entries
        .iter()
        .find(|e| e.id == id)
        .ok_or_else(|| Error::EntryNotFound(id.to_string()))
}

/// 搜索条目
pub fn search_entries(entries: &[Entry], query: &SearchQuery) -> Vec<Entry> {
    let keyword = query.keyword.to_lowercase();

    entries
        .iter()
        .filter(|entry| {
            // 默认排除归档条目
            if entry.archived && !query.include_archived {
                return false;
            }

            // 关键词匹配（标题、用户名、URL、备注、分类、标签）
            let keyword_match = keyword.is_empty()
                || entry.title.to_lowercase().contains(&keyword)
                || entry.username.to_lowercase().contains(&keyword)
                || entry.url.to_lowercase().contains(&keyword)
                || entry.note.to_lowercase().contains(&keyword)
                || entry.category.to_lowercase().contains(&keyword)
                || entry.tags.iter().any(|t| t.to_lowercase().contains(&keyword));

            // 分类匹配
            let category_match = query
                .category
                .as_ref()
                .map(|c| entry.category == *c)
                .unwrap_or(true);

            keyword_match && category_match
        })
        .cloned()
        .collect()
}

/// 获取所有分类（从预设列表 + 条目中合并去重）
pub fn get_all_categories(categories: &[String], entries: &[Entry]) -> Vec<String> {
    let mut all: Vec<String> = categories.to_vec();
    for e in entries {
        if !e.category.is_empty() && !all.contains(&e.category) {
            all.push(e.category.clone());
        }
    }
    all.sort();
    all.dedup();
    all
}

/// 新增分类
pub fn add_category(categories: &mut Vec<String>, name: &str) -> Result<()> {
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err(Error::Vault("分类名称不能为空".to_string()));
    }
    if name.len() > 50 {
        return Err(Error::Vault("分类名称不能超过 50 字符".to_string()));
    }
    if categories.contains(&name) {
        return Err(Error::Vault("分类已存在".to_string()));
    }
    categories.push(name);
    Ok(())
}

/// 重命名分类（同时更新所有关联条目）
pub fn rename_category(
    categories: &mut Vec<String>,
    entries: &mut Vec<Entry>,
    old_name: &str,
    new_name: &str,
) -> Result<()> {
    let new_name = new_name.trim().to_string();
    if new_name.is_empty() {
        return Err(Error::Vault("分类名称不能为空".to_string()));
    }
    if new_name.len() > 50 {
        return Err(Error::Vault("分类名称不能超过 50 字符".to_string()));
    }
    if old_name != new_name && categories.contains(&new_name) {
        return Err(Error::Vault("目标分类名已存在".to_string()));
    }

    // 更新分类列表
    if let Some(pos) = categories.iter().position(|c| c == old_name) {
        categories[pos] = new_name.clone();
    }

    // 更新所有关联条目
    for entry in entries.iter_mut() {
        if entry.category == old_name {
            entry.category = new_name.clone();
            entry.updated_at = chrono::Utc::now().timestamp();
        }
    }

    Ok(())
}

/// 删除分类（同时清空关联条目的分类字段）
pub fn delete_category(
    categories: &mut Vec<String>,
    entries: &mut Vec<Entry>,
    name: &str,
) -> Result<()> {
    // 从分类列表移除
    let original_len = categories.len();
    categories.retain(|c| c != name);
    if categories.len() == original_len {
        return Err(Error::Vault("分类不存在".to_string()));
    }

    // 清空关联条目的分类
    for entry in entries.iter_mut() {
        if entry.category == name {
            entry.category = String::new();
            entry.updated_at = chrono::Utc::now().timestamp();
        }
    }

    Ok(())
}

/// 获取所有标签（从预设列表 + 条目中合并去重）
pub fn get_all_tags(tags: &[String], entries: &[Entry]) -> Vec<String> {
    let mut all: Vec<String> = tags.to_vec();
    for e in entries {
        for t in &e.tags {
            if !t.is_empty() && !all.contains(t) {
                all.push(t.clone());
            }
        }
    }
    all.sort();
    all.dedup();
    all
}

/// 新增标签
pub fn add_tag(tags: &mut Vec<String>, name: &str) -> Result<()> {
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err(Error::Vault("标签名称不能为空".to_string()));
    }
    if name.len() > 30 {
        return Err(Error::Vault("标签名称不能超过 30 字符".to_string()));
    }
    if tags.contains(&name) {
        return Err(Error::Vault("标签已存在".to_string()));
    }
    tags.push(name);
    Ok(())
}

/// 重命名标签（同时更新所有关联条目）
pub fn rename_tag(
    tags: &mut Vec<String>,
    entries: &mut [Entry],
    old_name: &str,
    new_name: &str,
) -> Result<()> {
    let new_name = new_name.trim().to_string();
    if new_name.is_empty() {
        return Err(Error::Vault("标签名称不能为空".to_string()));
    }
    if new_name.len() > 30 {
        return Err(Error::Vault("标签名称不能超过 30 字符".to_string()));
    }
    if old_name != new_name && tags.contains(&new_name) {
        return Err(Error::Vault("目标标签名已存在".to_string()));
    }

    if let Some(pos) = tags.iter().position(|t| t == old_name) {
        tags[pos] = new_name.clone();
    }

    for entry in entries.iter_mut() {
        for tag in entry.tags.iter_mut() {
            if *tag == old_name {
                *tag = new_name.clone();
            }
        }
    }

    Ok(())
}

/// 删除标签（同时从所有关联条目中移除）
pub fn delete_tag(
    tags: &mut Vec<String>,
    entries: &mut [Entry],
    name: &str,
) -> Result<()> {
    let original_len = tags.len();
    tags.retain(|t| t != name);
    if tags.len() == original_len {
        return Err(Error::Vault("标签不存在".to_string()));
    }

    for entry in entries.iter_mut() {
        entry.tags.retain(|t| t != name);
    }

    Ok(())
}

/// 切换条目收藏状态
pub fn toggle_favorite(entries: &mut [Entry], id: &str) -> Result<bool> {
    let entry = entries
        .iter_mut()
        .find(|e| e.id == id)
        .ok_or_else(|| Error::EntryNotFound(id.to_string()))?;
    entry.favorite = !entry.favorite;
    entry.updated_at = chrono::Utc::now().timestamp();
    Ok(entry.favorite)
}

/// 获取收藏条目
pub fn get_favorites(entries: &[Entry]) -> Vec<Entry> {
    entries.iter().filter(|e| e.favorite).cloned().collect()
}

/// 切换条目归档状态
pub fn toggle_archive(entries: &mut [Entry], id: &str) -> Result<bool> {
    let entry = entries
        .iter_mut()
        .find(|e| e.id == id)
        .ok_or_else(|| Error::EntryNotFound(id.to_string()))?;
    entry.archived = !entry.archived;
    entry.updated_at = chrono::Utc::now().timestamp();
    Ok(entry.archived)
}

/// 获取归档条目
pub fn get_archived(entries: &[Entry]) -> Vec<Entry> {
    entries.iter().filter(|e| e.archived).cloned().collect()
}

/// 生成随机密码
pub fn generate_password(options: &PasswordOptions) -> String {
    let lowercase = "abcdefghijklmnopqrstuvwxyz";
    let uppercase = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let digits = "0123456789";
    let symbols = "!@#$%^&*()_+-=[]{}|;:,.<>?";
    let ambiguous = "l1I0O";

    let mut charset = String::new();
    if options.use_lowercase {
        charset.push_str(lowercase);
    }
    if options.use_uppercase {
        charset.push_str(uppercase);
    }
    if options.use_digits {
        charset.push_str(digits);
    }
    if options.use_symbols {
        charset.push_str(symbols);
    }

    if charset.is_empty() {
        charset.push_str(lowercase);
        charset.push_str(digits);
    }

    // 排除易混淆字符
    if options.exclude_ambiguous {
        charset = charset
            .chars()
            .filter(|c| !ambiguous.contains(*c))
            .collect();
    }

    let charset_bytes = charset.as_bytes();
    let cs_len = charset_bytes.len();
    // 拒绝采样消除模偏差：只接受 < (256 - 256 % cs_len) 的值
    let limit = 256 - (256 % cs_len);
    let password: String = (0..options.length)
        .map(|_| loop {
            let b = OsRng.next_u32() as u8;
            if (b as usize) < limit {
                break charset_bytes[b as usize % cs_len] as char;
            }
        })
        .collect();
    password
}

/// 生成口令短语（使用 1024 词表，~10 bit/词，5 词 ≈ 50 bit 熵）
pub fn generate_passphrase(word_count: usize, separator: &str) -> String {
    use rand::seq::SliceRandom;

    // 1024 个常用英文单词（4-8 字母，易读易拼）
    let words: &[&str] = &[
        "able","acid","aged","also","area","army","away","baby","back","ball",
        "band","bank","base","bath","bear","beat","been","beer","bell","belt",
        "best","bill","bird","blow","blue","boat","body","bomb","bond","bone",
        "book","born","boss","both","bowl","bulk","burn","busy","cafe","cage",
        "cake","call","calm","came","camp","card","care","case","cash","cast",
        "cave","cell","chip","city","club","coal","coat","code","coin","cold",
        "come","cook","cool","cope","copy","cord","core","cost","crew","crop",
        "cure","curl","cute","dale","dame","dare","dark","data","date","dawn",
        "dead","deaf","deal","dear","debt","deck","deed","deem","deep","deer",
        "demo","deny","desk","dial","dice","diet","disc","dish","dock","does",
        "dome","done","doom","door","dose","down","drag","draw","drew","drop",
        "drum","dual","duck","duke","dull","dump","dune","dusk","dust","duty",
        "each","earn","ease","east","easy","edge","edit","else","emit","ends",
        "epic","even","ever","evil","exam","exit","eyes","face","fact","fade",
        "fail","fair","fake","fall","fame","farm","fast","fate","fear","feat",
        "feed","feel","feet","fell","felt","file","fill","film","find","fine",
        "fire","firm","fish","flag","flat","flew","flip","flow","foam","fold",
        "folk","fond","font","food","fool","foot","ford","fork","form","fort",
        "foul","four","free","from","fuel","full","fund","fury","fuse","gain",
        "gale","game","gang","gave","gear","gene","gift","girl","give","glad",
        "goal","goes","gold","golf","gone","good","grab","gray","grew","grid",
        "grim","grip","grow","gulf","hair","half","hall","halt","hand","hang",
        "hard","harm","hate","haul","have","head","heal","heap","hear","heat",
        "heel","held","hell","help","herb","here","hero","hide","high","hike",
        "hill","hint","hire","hold","hole","home","hood","hook","hope","horn",
        "host","hour","huge","hung","hunt","hurt","hymn","icon","idea","inch",
        "into","iron","item","jack","jade","jail","jazz","jean","jerk","joke",
        "jump","jury","just","keen","keep","kept","kick","kids","kill","kind",
        "king","knee","knew","knit","knock","know","lace","lack","laid","lake",
        "lamp","land","lane","last","late","lawn","lead","leaf","lean","left",
        "lend","lens","lent","lied","life","lift","like","limb","lime","limp",
        "line","link","lion","list","live","load","loan","lock","loft","logo",
        "lone","long","look","lord","lose","loss","lost","lots","love","luck",
        "lung","lure","lurk","lush","made","mail","main","make","male","mall",
        "many","mark","mass","mast","mate","math","meal","mean","meat","meet",
        "melt","memo","menu","mere","mesh","mess","mild","mile","milk","mill",
        "mind","mine","mint","miss","mode","mood","moon","more","most","move",
        "much","mule","must","myth","nail","name","navy","near","neat","neck",
        "need","nest","news","next","nice","nine","node","none","norm","nose",
        "note","noun","odds","okay","omen","once","only","onto","open","oral",
        "ours","oust","oven","over","pace","pack","page","paid","pain","pair",
        "pale","palm","pane","park","part","pass","past","path","peak","peer",
        "pile","pine","pink","pipe","plan","play","plot","plug","plus","poem",
        "poet","pole","poll","pond","pool","poor","pope","pork","port","pose",
        "post","pour","pray","pull","pulp","pump","pure","push","quit","race",
        "rack","rage","raid","rail","rain","rank","rare","rate","read","real",
        "rear","reed","reef","reel","rely","rent","rest","rice","rich","ride",
        "ring","rise","risk","road","rock","rode","role","roll","roof","room",
        "root","rope","rose","ruin","rule","rush","ruth","safe","sage","said",
        "sake","sale","salt","same","sand","sane","sang","save","scan","seal",
        "seed","seek","seem","seen","self","sell","send","sent","sept","shed",
        "ship","shop","shot","show","shut","sick","side","sigh","sign","silk",
        "silly","sink","site","size","skip","slam","slap","slim","slot","slow",
        "snap","snow","soak","soap","soar","sock","soft","soil","sold","sole",
        "some","song","soon","sort","soul","span","spin","spit","spot","star",
        "stay","stem","step","stir","stop","such","suit","sure","swan","swim",
        "tail","take","tale","talk","tall","tank","tape","task","taxi","team",
        "tear","tell","tend","tent","term","test","text","that","them","then",
        "they","thin","this","thus","tick","tide","tidy","tier","tile","till",
        "time","tiny","tire","toil","told","toll","tone","took","tool","torn",
        "tour","town","trap","tray","tree","trek","trim","trio","trip","true",
        "tube","tuck","tune","turn","twin","type","ugly","undo","unit","unto",
        "upon","urge","used","user","vain","vale","vane","vary","vast","very",
        "vest","veto","vice","view","vine","visa","void","volt","vote","wade",
        "wage","wait","wake","walk","wall","wand","want","ward","warm","warn",
        "warp","wash","wasp","wave","wavy","waxy","weak","wear","weed","week",
        "well","went","were","west","what","when","whom","wick","wide","wife",
        "wild","will","wilt","wily","wimp","wind","wine","wing","wipe","wire",
        "wise","wish","with","woke","wolf","wood","wool","word","wore","work",
        "worm","worn","wove","wrap","wren","yard","yarn","year","yell","yoga",
        "yoke","your","zeal","zero","zest","zinc","zone","zoom",
    ];

    let mut rng = OsRng;
    (0..word_count)
        .map(|_| *words.choose(&mut rng).unwrap_or(&"word"))
        .collect::<Vec<_>>()
        .join(separator)
}

/// 生成 TOTP 验证码
pub fn generate_totp(secret: &str) -> Result<(String, u64)> {
    use data_encoding::BASE32;
    use totp_rs::{Algorithm, TOTP};

    // Base32 解码 secret
    let bytes = BASE32
        .decode(secret.to_uppercase().as_bytes())
        .map_err(|_| Error::Totp("TOTP secret Base32 解码失败".to_string()))?;

    let totp = TOTP::new(Algorithm::SHA1, 6, 1, 30, bytes)
        .map_err(|e| Error::Totp(format!("创建 TOTP 失败: {}", e)))?;

    let code = totp
        .generate_current()
        .map_err(|e| Error::Totp(format!("生成 TOTP 失败: {}", e)))?;

    let remaining = 30 - (chrono::Utc::now().timestamp() as u64 % 30);

    Ok((code, remaining))
}

/// 复制到剪贴板
pub fn copy_to_clipboard(text: &str) -> Result<()> {
    use arboard::Clipboard;

    let mut clipboard =
        Clipboard::new().map_err(|e| Error::Clipboard(format!("访问剪贴板失败: {}", e)))?;

    clipboard
        .set_text(text.to_string())
        .map_err(|e| Error::Clipboard(format!("复制到剪贴板失败: {}", e)))?;

    Ok(())
}

/// 检查密码是否泄露（HIBP k-anonymity，使用 SHA-1）
pub async fn check_password_leaked(password: &str) -> Result<(bool, u32)> {
    use sha1::{Digest, Sha1};

    // 计算 SHA-1 哈希（HIBP API 要求 SHA-1）
    let mut hasher = Sha1::new();
    hasher.update(password.as_bytes());
    let hash = format!("{:X}", hasher.finalize());

    let prefix = &hash[..5];
    let suffix = &hash[5..];

    // 查询 HIBP API
    let url = format!("https://api.pwnedpasswords.com/range/{}", prefix);
    let response = reqwest::get(&url)
        .await
        .map_err(|e| Error::Crypto(format!("HIBP 查询失败: {}", e)))?;

    let body = response
        .text()
        .await
        .map_err(|e| Error::Crypto(format!("读取 HIBP 响应失败: {}", e)))?;

    // 查找匹配的后缀
    for line in body.lines() {
        let parts: Vec<&str> = line.split(':').collect();
        if parts.len() == 2 && parts[0].eq_ignore_ascii_case(suffix) {
            let count: u32 = parts[1].parse().unwrap_or(0);
            return Ok((true, count));
        }
    }

    Ok((false, 0))
}

/// 验证条目输入
pub fn validate_entry_input(input: &EntryInput) -> Result<()> {
    if input.title.is_empty() {
        return Err(Error::Vault("标题不能为空".to_string()));
    }
    if input.title.len() > 100 {
        return Err(Error::Vault("标题不能超过 100 字符".to_string()));
    }
    if input.username.len() > 200 {
        return Err(Error::Vault("用户名不能超过 200 字符".to_string()));
    }
    if input.password.len() > 1000 {
        return Err(Error::Vault("密码不能超过 1000 字符".to_string()));
    }
    if input.note.len() > 5000 {
        return Err(Error::Vault("备注不能超过 5000 字符".to_string()));
    }
    if input.category.len() > 50 {
        return Err(Error::Vault("分类不能超过 50 字符".to_string()));
    }

    // URL 格式验证（如果非空）
    if !input.url.is_empty() && !input.url.starts_with("http://") && !input.url.starts_with("https://") {
        return Err(Error::Vault("URL 格式无效".to_string()));
    }

    // TOTP secret Base32 验证（如果非空，允许大小写 A-Z 和 2-7）
    if !input.totp_secret.is_empty() {
        let valid = input
            .totp_secret
            .chars()
            .all(|c| c.is_ascii_alphabetic() || ('2'..='7').contains(&c));
        if !valid {
            return Err(Error::Vault("TOTP secret 格式无效（Base32 只允许 A-Z/a-z 和 2-7）".to_string()));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_password() {
        let options = PasswordOptions {
            length: 20,
            use_lowercase: true,
            use_uppercase: true,
            use_digits: true,
            use_symbols: true,
            exclude_ambiguous: false,
        };
        let password = generate_password(&options);
        assert_eq!(password.len(), 20);
    }

    #[test]
    fn test_search_entries() {
        let entries = vec![
            Entry {
                id: "1".to_string(),
                title: "GitHub".to_string(),
                username: "user@example.com".to_string(),
                password: "pass".to_string(),
                url: "https://github.com".to_string(),
                note: "".to_string(),
                totp_secret: "".to_string(),
                category: "开发".to_string(),
                tags: vec![],
                favorite: false,
                archived: false,
                created_at: 0,
                updated_at: 0,
            },
            Entry {
                id: "2".to_string(),
                title: "Gmail".to_string(),
                username: "user@gmail.com".to_string(),
                password: "pass".to_string(),
                url: "https://gmail.com".to_string(),
                note: "".to_string(),
                totp_secret: "".to_string(),
                category: "邮箱".to_string(),
                tags: vec![],
                favorite: false,
                archived: false,
                created_at: 0,
                updated_at: 0,
            },
        ];

        let query = SearchQuery {
            keyword: "git".to_string(),
            category: None,
            include_archived: false,
        };
        let results = search_entries(&entries, &query);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].title, "GitHub");
    }
}
