<div align="center">

# byte-pass

**Local-first · Zero-knowledge · End-to-end encrypted password manager**

[中文](README.md) | English

![License](https://img.shields.io/badge/license-MIT-blue)
![Rust](https://img.shields.io/badge/Rust-1.75+-orange)
![Tauri](https://img.shields.io/badge/Tauri-v2-ffc131)
![Vue](https://img.shields.io/badge/Vue-3-42b883)

</div>

---

## Why byte-pass?

Your passwords **never leave your device**. byte-pass uses Argon2id key derivation + XChaCha20-Poly1305 end-to-end encryption. The master password exists only in local memory and is destroyed on close.

- 🔐 **Zero-knowledge** — No cloud, no backdoors, no data leaks
- 🖥️ **Three endpoints** — Desktop GUI / CLI / Terminal TUI
- 🏦 **Multi-vault** — Isolate passwords by context (personal, work, family)
- 🔑 **TOTP 2FA** — Built-in authenticator (Base32 / otpauth:// URI)
- 🫆 **Windows Hello** — Unlock with fingerprint / face / PIN (Windows)
- ♻️ **Trash** — Soft-delete with restore
- 🔒 **Auto-lock** — Idle timeout + system lock/sleep detection
- 🎨 **Theme system** — Dark/light themes + wallpaper + animations

---

## Screenshots

### Desktop

<div align="center">
  <img src="images/多保险库支持.png" width="45%" alt="Multi-vault" />
  <img src="images/详情.png" width="45%" alt="Entry detail" />
</div>
<div align="center">
  <img src="images/登录.png" width="45%" alt="Login" />
  <img src="images/自动锁定.png" width="45%" alt="Auto-lock" />
</div>
<div align="center">
  <img src="images/工具箱.png" width="45%" alt="Toolbox" />
  <img src="images/回收站.png" width="45%" alt="Trash" />
</div>
<div align="center">
  <img src="images/主题系统.png" width="45%" alt="Theme system" />
</div>

### Terminal

<div align="center">
  <img src="images/tui.png" width="70%" alt="TUI terminal interface" />
</div>

---

## Quick Start

### Desktop

```bash
git clone https://github.com/cicbyte/byte-pass.git
cd byte-pass/apps/desktop && pnpm install && pnpm tauri dev
```

### CLI

```bash
cargo build -p byte-pass-cli --release
bp init --name personal
bp add --vault personal
bp list --vault personal
bp vault default personal  # set default, no --vault needed after
```

### Shell (Interactive)

```bash
bp shell

personal> list
personal> get GitHub
personal> copy GitHub pass
personal> trash
personal> exit
```

### TUI (Terminal UI)

```bash
bp tui --vault personal
```

Keys: `←→` switch panels · `j/k` navigate · `c` copy password · `f` favorite · `/` search · `q` quit

---

## Features

### Password Management
- Entry CRUD (title, username, password, URL, notes, categories, tags)
- Trash (soft delete, restore, purge, empty)
- Favorites / Archive management
- Category + tag dual-axis organization
- Full-text search (title, username, URL, notes, tags)
- Password generator (custom length, charset, exclude ambiguous chars)
- Passphrase generation (1024-word dictionary, configurable word count & separator)
- TOTP two-factor codes (Base32 / otpauth:// URI; SHA256/SHA512, 8-digit, custom period)
- QR code generation
- Right-click context menu

### Security
- Argon2id key derivation (64 MiB memory)
- XChaCha20-Poly1305 encryption
- Automatic memory key zeroing (Zeroizing)
- Auto-lock (configurable idle timeout; also in CLI shell / TUI)
- Lock on system lock/sleep (Windows)
- Windows Hello quick unlock (fingerprint / face / PIN, DPAPI-sealed key)
- Password strength indicator
- HIBP leak check (Have I Been Pwned)
- Secure deletion (overwrite then delete)

### Data
- JSON / CSV export (CSV formula-injection escaped)
- Encrypted JSON export (fresh salt + nonce, re-importable)
- JSON / CSV / encrypted JSON import (with preview; password prompt for encrypted files)
- .bps vault file import
- Vault password change

### UI
- Toolbox (card grid, tools open in dialogs)
- Card / list dual view toggle
- Dark / light theme
- Custom wallpaper system
- Wallpaper blur, mask, panel transparency controls
- Animation system
- Empty state illustrations

---

## Architecture

```
byte-pass/
├── crates/core/          # Core encryption & business logic (Rust)
│   ├── src/crypto.rs     # Argon2id + XChaCha20-Poly1305
│   ├── src/vault.rs      # Vault file management
│   ├── src/model.rs      # Data models
│   └── src/commands/     # Business commands (CRUD, search, gen, TOTP, HIBP)
├── apps/desktop/         # Desktop (Tauri v2 + Vue 3)
│   ├── src/              # Vue 3 frontend
│   └── src-tauri/        # Tauri backend
└── apps/cli/             # CLI (clap + ratatui TUI)
    └── src/
```

| Layer | Stack |
|---|---|
| Crypto | Argon2id · XChaCha20-Poly1305 · SHA-1 (HIBP) |
| Backend | Rust · Tauri v2 |
| Frontend | Vue 3 · Vite · Ant Design Vue · Pinia |
| CLI | clap · ratatui · crossterm |
| Testing | pytest · uv · YAML |

---

## Testing

```bash
cd tests && uv sync
uv run pytest
```

---

## Contributing

1. Fork this repo
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit changes (`git commit -m 'feat: add amazing feature'`)
4. Push (`git push origin feature/amazing-feature`)
5. Open a Pull Request

---

## Security

| Component | Algorithm |
|---|---|
| Key derivation | Argon2id (64 MiB memory) |
| Encryption | XChaCha20-Poly1305 |
| Leak check | HIBP (SHA-1 k-anonymity) |
| Memory safety | Zeroizing (auto-zero on drop) |

---

## License

[MIT](LICENSE) © cicbyte
