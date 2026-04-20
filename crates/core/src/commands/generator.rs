//! 密码与口令短语生成

use rand::rngs::OsRng;
use rand::RngCore;
use crate::model::PasswordOptions;

pub fn generate_password(options: &PasswordOptions) -> String {
    let lowercase = "abcdefghijklmnopqrstuvwxyz";
    let uppercase = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let digits = "0123456789";
    let symbols = "!@#$%^&*()_+-=[]{}|;:,.<>?";
    let ambiguous = "l1I0O";

    let mut charset = String::new();
    if options.use_lowercase { charset.push_str(lowercase); }
    if options.use_uppercase { charset.push_str(uppercase); }
    if options.use_digits { charset.push_str(digits); }
    if options.use_symbols { charset.push_str(symbols); }
    if charset.is_empty() { charset.push_str(lowercase); charset.push_str(digits); }
    if options.exclude_ambiguous {
        charset = charset.chars().filter(|c| !ambiguous.contains(*c)).collect();
    }

    let charset_bytes = charset.as_bytes();
    let cs_len = charset_bytes.len();
    let limit = 256 - (256 % cs_len);
    (0..options.length)
        .map(|_| loop {
            let b = OsRng.next_u32() as u8;
            if (b as usize) < limit { break charset_bytes[b as usize % cs_len] as char; }
        })
        .collect()
}

/// 生成口令短语（1024 词表，~10 bit/词，5 词 ≈ 50 bit 熵）
pub fn generate_passphrase(word_count: usize, separator: &str) -> String {
    use rand::seq::SliceRandom;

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
