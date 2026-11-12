<div align="center">

# byte-pass

**Local-first · Zero-knowledge · End-to-end encrypted password manager**

[中文](README.md) | English

![License](https://img.shields.io/badge/license-MIT-blue)
![Rust](https://img.shields.io/badge/Rust-1.100+-orange)
![GPUI](https://img.shields.io/badge/GPUI-native-8a2be2)

</div>

---

## Why byte-pass?

Your passwords **never leave your device**. byte-pass uses Argon2id key derivation + XChaCha20-Poly1305 end-to-end encryption. The master password exists only in local memory and is destroyed on close.

- 🔐 **Zero-knowledge** — No cloud, no backdoors, no data leaks
- 🖥️ **Multi-platform** — Desktop GUI (native GPUI) / CLI / Terminal TUI / Mobile app, sharing one core
- 🏦 **Multi-vault** — Isolate passwords by context (personal, work, family)
- 🔑 **TOTP 2FA** — Built-in authenticator (Base32 / otpauth:// URI)
- 🫆 **Windows Hello** — Unlock with fingerprint / face / PIN (Windows)
- 🔗 **LAN sync** — Mobile pairs with desktop via QR / pairing string; ciphertext only, rollback-protected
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

### Desktop (native GPUI)

```bash
git clone https://github.com/cicbyte/byte-pass.git
cd byte-pass
cargo run -p byte-pass-gpui
```

> The legacy desktop app (Tauri v2 + Vue 3) lives in `apps/desktop`: `cd apps/desktop && pnpm install && pnpm tauri dev`.
> The VitePress documentation source is in the same directory; build with `pnpm docs:build` and read it embedded in the desktop app.

### CLI

```bash
cargo build -p byte-pass-cli --release

# Create a vault
bp init --name personal

# Add an entry
bp add --vault personal

# List entries
bp list --vault personal

# Set the default vault (no --vault needed afterwards)
bp vault default personal
```

### Shell (interactive)

```bash
# Enter the interactive shell — unlock once, then work without re-entering the password
bp shell

personal> list
personal> get GitHub
personal> copy GitHub pass
personal> trash
personal> exit
```

### TUI (terminal UI)

```bash
bp tui --vault personal
```

Shortcuts: `←→` switch panel · `j/k` navigate · `c` copy password · `f` favorite · `/` search · `q` quit

---

## Features

### Password management
- Entry CRUD (title, username, password, URL, note, category, tags)
- Right-side entry drawer (detail / edit / copy / favorite / archive / delete, live TOTP codes)
- Trash (soft-delete, restore, permanent delete, empty all)
- Favorites / Archive
- Categories + tags
- Full-text search (title, username, URL, note, tags)
- Password generator (custom length, charsets, exclude ambiguous characters)
- Passphrase generation (1024-word list, configurable word count and separator)
- TOTP code generation (Base32 / otpauth:// URI, SHA256/SHA512, 8 digits, custom period)

### Security
- Argon2id key derivation (64 MiB memory)
- XChaCha20-Poly1305 end-to-end encryption
- Memory keys auto-zeroized (Zeroizing)
- Auto-lock (configurable idle timeout; also in CLI Shell / TUI)
- System lock / sleep triggered auto-lock (Windows)
- Windows Hello quick unlock (fingerprint / face / PIN; master key sealed via DPAPI)
- Password strength meter
- HIBP breach check (Have I Been Pwned)

### Data
- JSON / CSV export (CSV escapes formula injection)
- Encrypted JSON export (fresh salt + nonce, re-importable)
- JSON / CSV / encrypted JSON import (preview with skip reasons)
- .bps vault file import
- Master password change
- LAN sync (desktop as server; HMAC pairing auth + revision rollback protection, QR / pairing string)

### Interface
- Toolbox (card-style tools, open in dialogs)
- Card / list view toggle
- Dark / light themes + 6 color presets + custom palette (themes importable / exportable as JSON)
- Custom wallpaper system (blur, mask, panel transparency)
- Animation system
- Quick search / quick add windows (global hotkeys, system tray)
- Embedded VitePress documentation (read in-app)
- Empty-state illustrations

---

## Architecture

```
byte-pass/
├── crates/core/           # Crypto & business logic (Rust)
│   ├── src/crypto.rs      # Argon2id + XChaCha20-Poly1305
│   ├── src/vault.rs       # Vault file management
│   ├── src/model.rs       # Data models
│   └── src/commands/      # Commands (CRUD, search, generator, TOTP, HIBP)
├── apps/desktop-gpui/     # Desktop app (GPUI + gpui-kit, current)
├── apps/desktop/          # Legacy desktop (Tauri v2 + Vue 3) + VitePress docs source
├── apps/app/              # Mobile app (Flutter)
└── apps/cli/              # CLI + TUI
    └── src/               # clap CLI + ratatui TUI
```

| Layer | Stack |
|---|---|
| Crypto | Argon2id · XChaCha20-Poly1305 · SHA-1 (HIBP) |
| Desktop | Rust · GPUI / gpui-kit · wry (WebView2 docs) |
| Legacy desktop | Tauri v2 · Vue 3 · Ant Design Vue |
| Mobile | Flutter |
| CLI | clap · ratatui · crossterm |
| Testing | cargo test · pytest · uv |

---

## Project layout

| Path | Description |
|---|---|
| `crates/core/` | Core library — crypto, models, business logic |
| `apps/desktop-gpui/` | Desktop app — native GPUI (current) |
| `apps/desktop/` | Legacy desktop — Tauri + Vue 3 (VitePress docs source) |
| `apps/app/` | Mobile app — Flutter |
| `apps/cli/` | CLI — `bp` + TUI |
| `tests/` | Test suite — pytest + YAML fixtures |
| `images/` | Screenshots |

---

## Testing

```bash
# Rust (core unit tests + CLI + desktop pure logic)
cargo test --workspace

# CLI integration tests
cd tests && uv sync

# Run all tests
uv run pytest

# Run a specific module
uv run pytest -m entry      # entry tests
uv run pytest -m vault      # vault tests
uv run pytest -m generator  # password generator tests
```

---

## Contributing

Contributions are welcome!

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'feat: add amazing feature'`)
4. Push the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

---

## License

[MIT License](LICENSE) © cicbyte
