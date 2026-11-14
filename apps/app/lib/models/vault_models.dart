/// vault 数据模型（与 Rust 端 crates/core/src/model.rs JSON 对齐）
library;

class VaultFile {
  final VaultHeader header;
  final List<int> ciphertext;

  VaultFile({required this.header, required this.ciphertext});

  factory VaultFile.fromJson(Map<String, dynamic> json) {
    return VaultFile(
      header: VaultHeader.fromJson(json['header'] as Map<String, dynamic>),
      ciphertext: (json['ciphertext'] as List).cast<int>(),
    );
  }

  Map<String, dynamic> toJson() => {
        'header': header.toJson(),
        'ciphertext': ciphertext,
      };
}

class VaultHeader {
  final int version;
  final int revision;
  final int updatedAt;
  final KdfParams kdf;
  final String cipher;
  final List<int> nonce;
  final String hint;

  VaultHeader({
    required this.version,
    this.revision = 0,
    this.updatedAt = 0,
    required this.kdf,
    required this.cipher,
    required this.nonce,
    this.hint = '',
  });

  factory VaultHeader.fromJson(Map<String, dynamic> json) {
    return VaultHeader(
      version: json['version'] as int? ?? 1,
      revision: json['revision'] as int? ?? 0,
      updatedAt: json['updated_at'] as int? ?? 0,
      kdf: KdfParams.fromJson(json['kdf'] as Map<String, dynamic>),
      cipher: json['cipher'] as String? ?? 'xchacha20poly1305',
      nonce: (json['nonce'] as List?)?.cast<int>() ?? [],
      hint: json['hint'] as String? ?? '',
    );
  }

  Map<String, dynamic> toJson() => {
        'version': version,
        'revision': revision,
        'updated_at': updatedAt,
        'kdf': kdf.toJson(),
        'cipher': cipher,
        'nonce': nonce,
        'hint': hint,
      };
}

class KdfParams {
  final String algorithm;
  final List<int> salt;
  final int memCost;
  final int timeCost;
  final int parallelism;

  KdfParams({
    required this.algorithm,
    required this.salt,
    required this.memCost,
    required this.timeCost,
    required this.parallelism,
  });

  factory KdfParams.fromJson(Map<String, dynamic> json) {
    return KdfParams(
      algorithm: json['algorithm'] as String? ?? 'argon2id',
      salt: (json['salt'] as List?)?.cast<int>() ?? [],
      memCost: json['mem_cost'] as int? ?? 65536,
      timeCost: json['time_cost'] as int? ?? 3,
      parallelism: json['parallelism'] as int? ?? 4,
    );
  }

  Map<String, dynamic> toJson() => {
        'algorithm': algorithm,
        'salt': salt,
        'mem_cost': memCost,
        'time_cost': timeCost,
        'parallelism': parallelism,
      };
}

class Entry {
  final String id;
  final String title;
  final String username;
  final String password;
  final String url;
  final String note;
  final String totpSecret;
  final String category;
  final List<String> tags;
  final bool favorite;
  final bool archived;
  final bool deleted;
  final int createdAt;
  final int updatedAt;

  Entry({
    required this.id,
    required this.title,
    this.username = '',
    this.password = '',
    this.url = '',
    this.note = '',
    this.totpSecret = '',
    this.category = '',
    this.tags = const [],
    this.favorite = false,
    this.archived = false,
    this.deleted = false,
    this.createdAt = 0,
    this.updatedAt = 0,
  });

  factory Entry.fromJson(Map<String, dynamic> json) {
    return Entry(
      id: json['id'] as String? ?? '',
      title: json['title'] as String? ?? '',
      username: json['username'] as String? ?? '',
      password: json['password'] as String? ?? '',
      url: json['url'] as String? ?? '',
      note: json['note'] as String? ?? '',
      totpSecret: json['totp_secret'] as String? ?? '',
      category: json['category'] as String? ?? '',
      tags: (json['tags'] as List?)?.cast<String>() ?? [],
      favorite: json['favorite'] as bool? ?? false,
      archived: json['archived'] as bool? ?? false,
      deleted: json['deleted'] as bool? ?? false,
      createdAt: json['created_at'] as int? ?? 0,
      updatedAt: json['updated_at'] as int? ?? 0,
    );
  }

  Map<String, dynamic> toJson() => {
        'id': id,
        'title': title,
        'username': username,
        'password': password,
        'url': url,
        'note': note,
        'totp_secret': totpSecret,
        'category': category,
        'tags': tags,
        'favorite': favorite,
        'archived': archived,
        'deleted': deleted,
        'created_at': createdAt,
        'updated_at': updatedAt,
      };

  /// 不可变更新（未传字段保持原值）
  Entry copyWith({
    String? title,
    String? username,
    String? password,
    String? url,
    String? note,
    String? totpSecret,
    String? category,
    List<String>? tags,
    bool? favorite,
    bool? deleted,
    int? updatedAt,
  }) =>
      Entry(
        id: id,
        title: title ?? this.title,
        username: username ?? this.username,
        password: password ?? this.password,
        url: url ?? this.url,
        note: note ?? this.note,
        totpSecret: totpSecret ?? this.totpSecret,
        category: category ?? this.category,
        tags: tags ?? this.tags,
        favorite: favorite ?? this.favorite,
        archived: archived,
        deleted: deleted ?? this.deleted,
        createdAt: createdAt,
        updatedAt: updatedAt ?? this.updatedAt,
      );
}

class VaultData {
  final List<Entry> entries;
  final List<String> categories;
  final List<String> tags;
  /// 常用资料：移动端不编辑，原样透传以免覆盖桌面端保存的数据
  final List<dynamic> commonFields;

  VaultData({
    this.entries = const [],
    this.categories = const [],
    this.tags = const [],
    this.commonFields = const [],
  });

  factory VaultData.fromJson(Map<String, dynamic> json) {
    return VaultData(
      entries: (json['entries'] as List?)
              ?.map((e) => Entry.fromJson(e as Map<String, dynamic>))
              .toList() ??
          [],
      categories: (json['categories'] as List?)?.cast<String>() ?? [],
      tags: (json['tags'] as List?)?.cast<String>() ?? [],
      commonFields: (json['common_fields'] as List?) ?? const [],
    );
  }

  Map<String, dynamic> toJson() => {
        'entries': entries.map((e) => e.toJson()).toList(),
        'categories': categories,
        'tags': tags,
        'common_fields': commonFields,
      };
}
