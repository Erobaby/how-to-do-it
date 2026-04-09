mod ai;
mod cache;
mod config;
mod history;
mod models;
mod quick;
mod repl;

use anyhow::Result;
use clap::Parser;

/// 用自然语言描述你想做的事，AI 帮你翻译成准确的命令行
#[derive(Parser)]
#[command(
    name = "how",
    version = "0.1.0",
    about = "AI-powered command-line assistant",
    long_about = None,
    disable_help_flag = true,
    disable_version_flag = true
)]
struct Cli {
    /// 显示帮助信息
    #[arg(long)]
    help: bool,

    /// 显示版本信息
    #[arg(long)]
    version: bool,

    /// 交互式配置
    #[arg(long)]
    config: bool,

    /// 要执行的自然语言查询
    query: Option<String>,
}

#[tokio::main]
async fn main() {
    if let Err(e) = run().await {
        eprintln!("❌ 错误: {}", e);
        std::process::exit(1);
    }
}

async fn run() -> Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let cli = Cli::parse();

    // Handle flags that don't need config
    if cli.help {
        print_help();
        return Ok(());
    }

    if cli.version {
            println!("📦 how version {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    if cli.config {
        return run_config_interactive();
    }

    // Load config for normal operation
    let config = match config::Config::load() {
        Ok(c) => c,
        Err(e) if e.to_string().contains("Config file created") => {
            eprintln!("{}", e);
            std::process::exit(1);
        }
        Err(e) => {
            return Err(e);
        }
    };

    // Initialize cache and history
    let cache = cache::Cache::new(&config)?;
    let history = history::History::new(&config)?;
    let ai = ai::AiClient::new(&config);

    if let Some(query) = cli.query {
        quick::run(&query, &cache, &history, &ai).await?;
    } else {
        // No query provided, enter REPL mode
        repl::run(&cache, &history, &ai).await?;
    }

    Ok(())
}

fn print_help() {
    println!(r#"how - AI 命令行助手

用法:
  how [选项] [自然语言描述]

选项:
  --help     显示帮助信息
  --version  显示版本信息
  --config   交互式配置

示例:
  how 如何查看当前目录下的所有文件
  how --config
  how --version
"#);
}

fn run_config_interactive() -> Result<()> {
    println!("\n⚙️  交互式配置\n");

    let config_path = config::get_config_path().join("config.toml");
    let mut cfg = if config_path.exists() {
        config::Config::load().unwrap_or_default()
    } else {
        config::Config::default()
    };

    // Configure AI base_url
    println!("🌐 AI Base URL:");
    println!("   当前: {}", cfg.ai.base_url);
    print!("   ➜ 新值 (直接回车保持不变): ");
    std::io::Write::flush(&mut std::io::stdout())?;
    let mut input = String::new();
    if std::io::stdin().read_line(&mut input)? > 0 {
        let input = input.trim();
        if !input.is_empty() {
            cfg.ai.base_url = input.to_string();
        }
    }

    // Configure AI model
    println!("\n🤖 AI Model:");
    println!("   当前: {}", cfg.ai.model);
    print!("   ➜ 新值 (直接回车保持不变): ");
    std::io::Write::flush(&mut std::io::stdout())?;
    input.clear();
    if std::io::stdin().read_line(&mut input)? > 0 {
        let input = input.trim();
        if !input.is_empty() {
            cfg.ai.model = input.to_string();
        }
    }

    // Configure API key
    println!("\n🔑 API Key:");
    println!("   当前: {}", if cfg.ai.api_key.is_empty() { "(未设置)" } else { "****" });
    print!("   ➜ 新值 (直接回车保持不变): ");
    std::io::Write::flush(&mut std::io::stdout())?;
    input.clear();
    if std::io::stdin().read_line(&mut input)? > 0 {
        let input = input.trim();
        if !input.is_empty() {
            cfg.ai.api_key = input.to_string();
        }
    }

    // Configure cache TTL
    println!("\n⏱️  缓存 TTL (小时):");
    println!("   当前: {}", cfg.cache.ttl_hours);
    print!("   ➜ 新值 (直接回车保持不变): ");
    std::io::Write::flush(&mut std::io::stdout())?;
    input.clear();
    if std::io::stdin().read_line(&mut input)? > 0 {
        let input = input.trim();
        if !input.is_empty() {
            if let Ok(ttl) = input.parse() {
                cfg.cache.ttl_hours = ttl;
            }
        }
    }

    // Save config
    let config_dir = config::get_config_path();
    std::fs::create_dir_all(&config_dir)?;
    let config_str = toml::to_string_pretty(&cfg)?;
    std::fs::write(&config_path, &config_str)?;
    println!("\n✅ 配置已保存到: {}", config_path.display());

    Ok(())
}

fn show_history(history: &history::History, limit: usize) -> Result<()> {
    let entries = history.recent(limit)?;
    
    if entries.is_empty() {
        println!("📭 暂无历史记录。");
        return Ok(());
    }

    println!("📜 最近 {} 条历史记录：\n", entries.len());
    for entry in entries {
        let chosen = entry.chosen_command.as_deref().unwrap_or("(未选择)");
        println!("  ❓ {}", entry.query_text);
        println!("  ➜  {}\n", chosen);
    }

    Ok(())
}
