# Proxy Bridge Manager - 代理桥接管理器

[English](README.md)

一个 Linux 桌面 GUI 应用，用于管理代理设置，将 Ubuntu 虚拟机的代理流量桥接到宿主机代理客户端（如 FlClash、Clash Verge）。

## 功能特性

- 独立管理 5 个组件的代理：
  - **终端** - `~/.bashrc` 和 `~/.profile` 中的环境变量（`http_proxy`、`https_proxy`、`all_proxy`）
  - **GNOME 桌面** - 通过 `gsettings` 设置代理，影响 Firefox 等浏览器
  - **apt** - `/etc/apt/apt.conf.d/99proxy` 配置文件
  - **snap** - `snap set system proxy.*`
  - **git** - `git config --global http.proxy`
- 一键全部开启/关闭
- 支持 HTTP 和 SOCKS5 代理类型
- 自动检测系统语言（中文/英文）
- 自动检测深色/浅色主题
- 需要提权的操作（apt、snap）只弹出一次授权对话框
- 操作失败时支持重试或取消

## 界面说明

界面包含：
- 顶部：主机地址、端口、代理类型输入框
- 中部：「全部开启」/「全部关闭」按钮
- 下部：各组件的独立开关
- 底部：状态栏，显示已启用代理的组件数量

## 系统要求

- Ubuntu 20.04+（或其他带 GTK3 的 Linux 发行版）
- Rust 工具链（[rustup.rs](https://rustup.rs)）
- GTK3 开发库

## 安装

### 安装依赖

根据你要编译的版本选择安装对应的依赖：

```bash
# GTK3（Ubuntu 20.04+）
sudo apt install libgtk-3-dev

# GTK4（Ubuntu 22.04+）
sudo apt install libgtk-4-dev
```

### 从源码构建

```bash
git clone https://github.com/Stud-MuYi/proxy-bridge-manager.git
cd proxy-bridge-manager
```

根据你的系统编译对应版本：

```bash
# GTK3 - 推荐用于 Ubuntu 20.04+
cargo build --release -p gui-gtk3

# GTK4 - 用于 Ubuntu 22.04+
cargo build --release -p gui-gtk4
```

### 全局安装

安装脚本会自动检测你编译了哪些版本并进行安装：

```bash
sudo ./install.sh
```

脚本会安装辅助脚本、PolicyKit 策略文件、图标和对应的桌面快捷方式。如果没有找到任何编译产物，会显示错误信息和编译指引。

### 打包 .deb（可选）

```bash
cargo install cargo-deb
cargo deb -p gui-gtk3
```

生成的 `.deb` 文件位于 `target/debian/`。

## 使用方法

### 图形界面

从应用菜单启动，或在终端运行：

```bash
proxy-bridge-manager-gtk3
```

1. 输入主机 IP 地址（默认：`10.211.55.2`，即 Parallels 虚拟机中 macOS 宿主机的地址）
2. 输入端口（默认：`7890`）
3. 选择代理类型：HTTP 或 SOCKS5
4. 单独切换各组件的开关，或使用「全部开启」/「全部关闭」按钮

### 工作原理

- **终端**：在 `~/.bashrc` 和 `~/.profile` 中插入/移除 `export http_proxy=...` 代码块，使用标记注释（`# >>> flclash-proxy-manager >>>`）定位
- **GNOME**：通过 `gsettings` 将 `org.gnome.system.proxy` 设置为手动模式
- **apt**：通过 `pkexec` 写入 `/etc/apt/apt.conf.d/99proxy`（需要授权）
- **snap**：通过 `pkexec` 调用 `snap set system proxy.*`（需要授权）
- **git**：执行 `git config --global http.proxy`

需要提权的操作（apt、snap）通过辅助脚本合并为一次 `pkexec` 调用，因此只需授权一次。

## GTK3 与 GTK4 版本说明

本项目提供两个前端版本：

| | GTK3 | GTK4 |
|---|---|---|
| 目录 | `gui-gtk3/` | `gui-gtk4/` |
| 二进制文件 | `proxy-bridge-manager-gtk3` | `proxy-bridge-manager-gtk4` |
| 最低 Ubuntu 版本 | 20.04 | 22.04（需 backports） |
| 依赖 | `libgtk-3-dev` | `libgtk-4-dev` |

**为什么提供两个版本？**

- **GTK3**：兼容性最好。Ubuntu 20.04 默认自带 GTK 3.24，只需安装 `-dev` 头文件即可编译。推荐大多数用户使用。
- **GTK4**：现代工具包，具有更好的 Wayland 支持、CSS 渲染和无障碍功能。需要 GTK 4.x，Ubuntu 22.04+ 可用。

两个版本共享相同的核心逻辑（`core/` 库）、国际化翻译和代理辅助脚本。请根据你的 Ubuntu 版本和偏好选择。

### 构建 GTK4 版本

```bash
sudo apt install libgtk-4-dev
cargo build --release -p gui-gtk4
```

GTK4 编译产物位于 `target/release/proxy-bridge-manager-gtk4`。

## 项目结构

```
proxy-bridge-manager/
├── Cargo.toml              # 工作区定义
├── core/                   # 共享库（国际化 + 代理逻辑）
│   └── src/
│       ├── i18n.rs         # 中英文翻译
│       └── proxy/
│           ├── mod.rs      # ProxyConfig、ProxyType、batch_privileged()
│           ├── bashrc.rs   # 终端代理（~/.bashrc）
│           ├── gnome.rs    # GNOME 代理（gsettings）
│           ├── apt.rs      # apt 代理（/etc/apt/apt.conf.d/）
│           ├── snap.rs     # snap 代理（snap set）
│           └── git.rs      # git 代理（git config）
├── gui-gtk3/               # GTK3 前端
├── gui-gtk4/               # GTK4 前端
├── debian/                 # 打包文件
│   ├── proxy-helper.sh     # pkexec 辅助脚本
│   ├── com.proxy-bridge-manager.policy  # PolicyKit 策略
│   ├── com.proxy-bridge-manager.gtk3.desktop  # GTK3 桌面入口
│   └── com.proxy-bridge-manager.desktop       # GTK4 桌面入口
└── icons/
    └── proxy-bridge-manager.svg
```

## 背景故事

想了解这个项目的由来？请阅读 [STORY.md](STORY.md)。

## 特别鸣谢

- [Claude Code](https://docs.anthropic.com/en/docs/claude-code) — 提供 AI Agent 框架支持
- [小米 MiMo](https://mimo.xiaomi.com) — 提供的免费额度

## 作者

**Stud-MuYi**（木易同学）- [GitHub](https://github.com/Stud-MuYi)

## 许可证

[MIT](LICENSE) - Copyright (c) 2026 Stud-MuYi (木易同学)
