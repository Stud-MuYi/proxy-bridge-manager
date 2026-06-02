# Proxy Bridge Manager

[中文文档](README_zh-CN.md)

A Linux desktop GUI application for managing proxy settings, designed to bridge proxy traffic from an Ubuntu VM to a host proxy client (e.g. FlClash, Clash Verge).

## Features

- Manage proxy for 5 components independently:
  - **Terminal** - `~/.bashrc` and `~/.profile` environment variables (`http_proxy`, `https_proxy`, `all_proxy`)
  - **GNOME Desktop** - `gsettings` proxy for browsers like Firefox
  - **apt** - `/etc/apt/apt.conf.d/99proxy`
  - **snap** - `snap set system proxy.*`
  - **git** - `git config --global http.proxy`
- One-click enable/disable all components
- Supports HTTP and SOCKS5 proxy types
- Auto-detects system language (Chinese / English)
- Auto-detects dark/light theme
- Single authorization prompt for batch privileged operations (apt, snap)
- Retry dialog on failure with cancel support

## UI Overview

The UI consists of:
- Host address, port, and proxy type inputs at the top
- "Enable All" / "Disable All" buttons
- Per-component toggle switches
- Status bar showing how many components have proxy enabled

## Requirements

- Ubuntu 20.04+ (or any Linux with GTK3)
- Rust toolchain ([rustup.rs](https://rustup.rs))
- GTK3 development libraries

## Installation

### Install Dependencies

Choose the dependencies based on which version you want to build:

```bash
# GTK3 (Ubuntu 20.04+)
sudo apt install libgtk-3-dev

# GTK4 (Ubuntu 22.04+)
sudo apt install libgtk-4-dev
```

### Build from Source

```bash
git clone https://github.com/Stud-MuYi/proxy-bridge-manager.git
cd proxy-bridge-manager
```

Build the version that matches your system:

```bash
# GTK3 - recommended for Ubuntu 20.04+
cargo build --release -p gui-gtk3

# GTK4 - for Ubuntu 22.04+
cargo build --release -p gui-gtk4
```

### Install System-wide

The install script automatically detects which binaries you built and installs them:

```bash
sudo ./install.sh
```

It will install the helper script, PolicyKit policy, icon, and desktop files for the versions you built. If neither binary is found, it will show an error with build instructions.

### Build .deb Package (optional)

```bash
cargo install cargo-deb
cargo deb -p gui-gtk3
```

The `.deb` file will be in `target/debian/`.

## Usage

### GUI

Launch from application menu or run:

```bash
proxy-bridge-manager-gtk3
```

1. Enter the host IP address (default: `10.211.55.2`, the macOS host in Parallels VM)
2. Enter the port (default: `7890`)
3. Select proxy type: HTTP or SOCKS5
4. Toggle individual components or use "Enable All" / "Disable All"

### How It Works

- **Terminal**: Injects/removes `export http_proxy=...` blocks in `~/.bashrc` and `~/.profile` using marker comments (`# >>> flclash-proxy-manager >>>`)
- **GNOME**: Uses `gsettings` to set `org.gnome.system.proxy` to manual mode
- **apt**: Writes `/etc/apt/apt.conf.d/99proxy` via `pkexec` (requires authorization)
- **snap**: Calls `snap set system proxy.*` via `pkexec` (requires authorization)
- **git**: Runs `git config --global http.proxy`

Privileged operations (apt, snap) use a single `pkexec` call per batch via a helper script, so you only need to authorize once.

## GTK3 vs GTK4

This project provides two frontend versions:

| | GTK3 | GTK4 |
|---|---|---|
| Crate | `gui-gtk3/` | `gui-gtk4/` |
| Binary | `proxy-bridge-manager-gtk3` | `proxy-bridge-manager-gtk4` |
| Min Ubuntu | 20.04 | 22.04 (with backports) |
| Dependencies | `libgtk-3-dev` | `libgtk-4-dev` |

**Why two versions?**

- **GTK3**: Maximum compatibility. Ubuntu 20.04 ships GTK 3.24 by default, so no additional packages are needed beyond the `-dev` headers. Recommended for most users.
- **GTK4**: Modern toolkit with better Wayland support, CSS rendering, and accessibility. Requires GTK 4.x which is available on Ubuntu 22.04+.

Both versions share the same core logic (`core/` crate), i18n translations, and proxy helper script. Choose based on your Ubuntu version and preference.

### Build GTK4

```bash
sudo apt install libgtk-4-dev
cargo build --release -p gui-gtk4
```

The GTK4 binary will be at `target/release/proxy-bridge-manager-gtk4`.

## Project Structure

```
proxy-bridge-manager/
├── Cargo.toml              # Workspace definition
├── core/                   # Shared library (i18n + proxy logic)
│   └── src/
│       ├── i18n.rs         # Chinese/English translations
│       └── proxy/
│           ├── mod.rs      # ProxyConfig, ProxyType, batch_privileged()
│           ├── bashrc.rs   # Terminal proxy via ~/.bashrc
│           ├── gnome.rs    # GNOME proxy via gsettings
│           ├── apt.rs      # apt proxy via /etc/apt/apt.conf.d/
│           ├── snap.rs     # snap proxy via snap set
│           └── git.rs      # git proxy via git config
├── gui-gtk3/               # GTK3 frontend
├── gui-gtk4/               # GTK4 frontend
├── debian/                 # Packaging files
│   ├── proxy-helper.sh     # pkexec helper for apt/snap
│   ├── com.proxy-bridge-manager.policy  # PolicyKit policy
│   ├── com.proxy-bridge-manager.gtk3.desktop  # GTK3 desktop entry
│   └── com.proxy-bridge-manager.desktop       # GTK4 desktop entry
└── icons/
    └── proxy-bridge-manager.svg
```

## The Story

Curious about how this project came to be? Read [STORY.md](STORY.md).

## Acknowledgments

- [Claude Code](https://docs.anthropic.com/en/docs/claude-code) — AI agent framework support
- [Xiaomi MiMo](https://mimo.xiaomi.com) — free credits provided

## Author

**Stud-MuYi** (木易同学) - [GitHub](https://github.com/Stud-MuYi)

## License

[MIT](LICENSE) - Copyright (c) 2026 Stud-MuYi (木易同学)
