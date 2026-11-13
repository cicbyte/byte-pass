<div align="center">

# byte-pass

**A local password manager**

[中文](README.md) | English

![License](https://img.shields.io/badge/license-MIT-blue)
![Rust](https://img.shields.io/badge/Rust-1.100+-orange)
![GPUI](https://img.shields.io/badge/GPUI-native-8a2be2)

</div>

---

## Why byte-pass?

Passwords stay on your machine, and opening the vault requires your master password. Your phone can sync with the desktop over the local network.

- 🔐 **Local storage** — Vault files stay on your device, with no cloud service
- 🖥️ **Multi-platform** — Desktop / CLI / terminal UI / mobile app share the data format
- 🏦 **Multi-vault** — Separate passwords by context (personal, work, family)
- 🔑 **One-time codes** — Add a secret to an entry to see the 6-digit code and countdown
- 🫆 **Windows Hello** — Fingerprint / face / PIN quick unlock (Windows)
- 🔗 **LAN sync** — Pair a phone with the desktop by QR or pairing string
- ♻️ **Trash** — Restore deleted entries
- 🔒 **Auto-lock** — Locks after idle time or system lock
- 🎨 **Theme system** — Dark/light + 6 color presets + wallpaper + animations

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

> The VitePress documentation source is in `apps/docs`: `cd apps/docs && pnpm install && pnpm build`, then rebuild with `cargo build`; the output is bundled next to the exe as `docs/` and read inside the app.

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
- Right-side entry drawer (detail / edit / copy / favorite / archive / delete, live one-time codes)
- Trash (soft-delete, restore, permanent delete, empty all)
- Favorites / Archive
- Categories + tags
- Full-text search (title, username, URL, note, tags)
- Password generator (custom length, charsets, exclude ambiguous characters)
- Passphrase generation (1024-word list, configurable word count and separator)
- One-time codes: add a code secret or otpauth link to an entry to see the current 6-digit code and countdown (supports 8 digits and custom refresh periods)

### Security
- Vault encrypted and stored locally; opening requires the master password
- Locking clears password data from memory
- Auto-lock (configurable idle timeout; also in CLI and terminal UI)
- System lock / sleep auto-lock (Windows)
- Windows Hello quick unlock (fingerprint / face / PIN)
- Password strength meter
- Breached-password check against Have I Been Pwned; only the hash prefix is sent

### Data
- JSON / CSV export (CSV escapes formula injection)
- Password-protected JSON export (re-import with the password)
- JSON / CSV / password-protected JSON import (with preview)
- .bps vault file import
- Master password change
- LAN sync (pair by QR or pairing string; transfers only the encrypted vault, older versions cannot overwrite newer ones)

### Interface
- Toolbox (card-style tools, open in dialogs)
- Card / list view toggle
- Dark / light themes + 6 color presets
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
├── apps/docs/             # VitePress documentation source
├── apps/app/              # Mobile app (Flutter)
└── apps/cli/              # CLI + TUI
    └── src/               # clap CLI + ratatui TUI
```

| Layer | Stack |
|---|---|
| Crypto | Argon2id · XChaCha20-Poly1305 · SHA-1 (HIBP) |
| Desktop | Rust · GPUI / gpui-kit · wry (WebView2 docs) |
| Mobile | Flutter |
| CLI | clap · ratatui · crossterm |
| Testing | cargo test · pytest · uv |

---

## Project layout

| Path | Description |
|---|---|
| `crates/core/` | Core library — crypto, models, business logic |
| `apps/desktop-gpui/` | Desktop app — native GPUI (current) |
| `apps/docs/` | VitePress documentation source (output bundled with the app) |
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
