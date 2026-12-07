# aic

个人 CLI 工具箱，目前包含：

- `aic search`：网络搜索，返回带正文摘录的排序结果
- `aic fetch`：抓取网页，返回清洗后的 markdown 正文
- `aic config`：查看或初始化 `~/.pish/aic.json`
- `aic patch`：替换文件里的 AI 能力说明块
- `aic update`：更新到最新版本

aic 是独立工具，也可以和 pish 一起安装。

## 安装

### Windows

```powershell
irm https://github.com/audsiui/aic/releases/latest/download/aic-installer.ps1 | iex
```

安装后新开终端：

```powershell
aic --version
```

### Linux

```bash
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/audsiui/aic/releases/latest/download/aic-installer.sh | sh
```

如果解压提示缺少 `xz`：

```bash
apt-get update && apt-get install -y xz-utils
```

默认安装到 `~/.pish/bin`；设置 `PISH_HOME` 时安装到 `$PISH_HOME/bin`。

### 随 pish 一起安装

Windows：

```powershell
irm https://raw.githubusercontent.com/audsiui/pish/main/install.ps1 | iex
```

Linux：

```bash
curl -fsSL https://raw.githubusercontent.com/audsiui/pish/main/install.sh | sh
```

## 使用

```bash
aic search "rust async runtime" -n 5
aic fetch https://example.com
aic config --init
aic config
aic patch
aic update
```

### 能力块 patch

```bash
aic patch
```

默认目标是 pish 工作区的 `AGENTS.md`，也可以选择手动输入完整文件路径。  
它只替换下面的标记块，块内容用来告诉 AI 自己有哪些能力：

```markdown
<!-- aic:capabilities:begin -->
...
<!-- aic:capabilities:end -->
```

没找到标记时追加到文件末尾；写入前会生成 `.bak` 备份。  
不打开编辑器、直接写入：

```bash
aic patch --file /path/to/AGENTS.md --text "## AI capabilities"
aic patch --file /path/to/AGENTS.md --stdin < capabilities.md
```

编辑器取 `$VISUAL` / `$EDITOR`；未设置时 Windows 用 `notepad`，Linux 用 `vi`。

配置文件：`~/.pish/aic.json`，也可以设置 `AIC_CONFIG` 指向其他路径。  
Keenable API key 可通过 `keenable.api_key` 或 `KEENABLE_API_KEY` 配置；不填时使用 keyless 模式。

## 从源码构建

```bash
cargo build --release
```
