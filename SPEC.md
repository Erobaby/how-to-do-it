# how-to-do-it

> 用自然语言描述你想做的事，AI 帮你翻译成准确的命令行。

## 功能概览

- **快速模式**：`how <自然语言>` → 输出候选命令 → 退出
- **交互模式**（REPL）：`how` 启动提示符，连续查询，候选命令带角标和参数说明，输入序号选中
- **缓存**：SQLite 本地缓存，相同查询直接返回，不耗 API
- **历史**：记录每次查询和选中的命令
- **通用型**：支持所有 Linux/macOS 命令

## 技术栈

- Rust (stable)
- SQLite (rusqlite)
- Clap (CLI)
- Reqwest (HTTP client)
- Serde + Toml (配置)

## AI 接口

OpenAI API 兼容（base_url 可配置），默认调用 `gpt-4o-mini`。
API Key 存储在 `~/.config/how-to-do-it/config.toml`。

## 数据存储

- **Cache**：按 query 文本 SHA256 做缓存 Key，TTL 30 天
- **History**：记录 query + chosen_command + mode + timestamp

## 输出格式

```
$ how 查看当前目录下所有文件

候选命令：

[1] ls -la
    说明：-l 详细格式，-a 包含隐藏文件（.开头）

[2] ls -lah
    说明：同上，-h 人类可读大小单位

[3] find . -maxdepth 1
    说明：只显示当前层级，不递归子目录

输入序号选择，或按 Ctrl+C 退出：
```

## 交互模式 (REPL)

```
$ how

how> 查看端口占用
[1] lsof -i :8080
    说明：查看 8080 端口被哪个进程占用

[2] netstat -tulpn | grep 8080
    说明：查看 TCP/UDP 端口监听状态

how> q
再见！
```

## 安装方式

- ** crates.io **：`cargo install how-to-do-it`
- ** Homebrew **：`brew install how-to-do-it`
- ** Shell 脚本**：`curl -sSL https://.../install.sh | bash`

## 配置文件

`~/.config/how-to-do-it/config.toml`：

```toml
[ai]
base_url = "https://api.openai.com/v1"
model = "gpt-4o-mini"
api_key = "YOUR_API_KEY_HERE"

[cache]
ttl_hours = 720
db_path = "~/.local/share/how-to-do-it/cache.db"
```

## 项目结构

```
how-to-do-it/
├── Cargo.toml
├── src/
│   ├── main.rs        # CLI 入口，clap 解析
│   ├── repl.rs        # REPL 交互模式
│   ├── quick.rs       # 快速单次查询模式
│   ├── ai.rs          # OpenAI API 调用 + prompt 构建
│   ├── cache.rs       # SQLite 缓存层
│   ├── config.rs      # 配置文件读取
│   └── history.rs     # 命令历史写入
├── install.sh
├── Homebrew/
│   └── how-to-do-it.rb
└── tests/
```
