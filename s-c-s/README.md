---
title: Simple Channel Chat
subtext: Lightweight terminal chat CLI with channels, multi-tab DMs, and real-time autocomplete.
order: 3
portfolioMode: summary
date: Nov 2026
stack: [Rust, ratatui, crossbeam-channel, TCP]
extent: [Develop]
contribution: Solo Developer
category: Personal
images:
  - https://raw.githubusercontent.com/Zouziszzm/Rust/main/s-c-s/screenshots/01-channel-view.png
  - https://raw.githubusercontent.com/Zouziszzm/Rust/main/s-c-s/screenshots/02-direct-message.png
  - https://raw.githubusercontent.com/Zouziszzm/Rust/main/s-c-s/screenshots/03-autocomplete.png
  - https://raw.githubusercontent.com/Zouziszzm/Rust/main/s-c-s/screenshots/04-help-menu.png
---

# s-c-s — Simple Channel Chat

## Portfolio

**s-c-s** (Simple Channel Chat) is a text-only terminal chat application built in Rust with channels, direct messaging, and multi-tab conversations. It runs over local networks or VPNs (like Tailscale) without requiring external accounts or third-party web services.

A lightweight TCP server coordinates in-memory channels with random or custom channel codes. The client features a multi-tab `ratatui` terminal interface: broadcast channel chat on one tab, 1-on-1 private DM conversations on separate tabs, a real-time `/dm` autocomplete dropdown, and a live searchable member directory for busy rooms.

Packaged to be installed globally and run like `nvim` (`cargo install --path .`), it supports both an interactive arrow-key setup prompt and non-interactive command-line flags for instant pair programming or coordination.

### Features

- **Multi-Tab Conversations**: Dedicated tabs for the main channel and each active private DM (`[ #ABC123 ] [ @Malik ]`), switched with <kbd>Tab</kbd> or <kbd>Shift</kbd>+<kbd>Tab</kbd>.
- **Real-Time `/dm` Autocomplete**: Typing `/dm ` or `/dm <prefix>` pops up an interactive completion overlay to cycle and select users.
- **Searchable Member Picker**: `/dm` opens a dialog with a live search bar (`Search Member: 🔍 malik▎`) to filter members on the fly.
- **Custom Channel IDs**: Join or create rooms with custom human-readable names (`--create team-chat`) or 6-character random codes.
- **Local History Persistence**: Optional channel persistence stored locally in JSONL format under `~/.local/share/s-c-s/`.

### Usage

Install globally and run from anywhere:

```bash
cargo install --path .
s-c-s
```

Non-interactive launch:

```bash
# Create custom channel
s-c-s --server 127.0.0.1:4000 --nick Farhaan --create my-room

# Join channel
s-c-s --server 127.0.0.1:4000 --nick Malik --join my-room
```

### Shortcuts

- **Tabs & Chat**: <kbd>Tab</kbd> switch conversation / complete autocomplete · <kbd>Shift</kbd>+<kbd>Tab</kbd> previous tab · <kbd>Enter</kbd> send / open DM · <kbd>Esc</kbd> return to channel / cancel
- **Editing & Navigation**: Mouse Wheel / <kbd>PgUp</kbd> / <kbd>PgDn</kbd> scroll · <kbd>Left</kbd> / <kbd>Right</kbd> cursor · <kbd>Ctrl</kbd>+<kbd>W</kbd> delete word · <kbd>Ctrl</kbd>+<kbd>U</kbd> clear line
- **Commands**: `/dm` open member picker · `/dm <user> <message>` send direct message · `/close` close active DM tab · `/savechat` toggle history · `/help` toggle help · <kbd>Ctrl</kbd>+<kbd>C</kbd> quit

## Development

```bash
cargo run --bin chat-server
cargo run
cargo test
```

<!-- portfolio-jp
**s-c-s**（Simple Channel Chat）は、Rustで構築されたチャンネル機能・ダイレクトメッセージ・マルチタブ会話対応のターミナルチャットCLIです。外部アカウントやWebサービスを必要とせず、ローカルネットワークやTailscaleなどのVPN上で軽量なTCPサーバーを介して動作し、リアルタイムの`/dm`オートコンプリートやメンバー検索ダイアログを備えています。
-->
