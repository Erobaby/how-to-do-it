mod ai;
mod cache;
mod config;
mod history;
mod models;
mod quick;
mod repl;

use anyhow::Result;
use clap::{Parser, Subcommand};

/// 用自然语言描述你想做的事，AI 帮你翻译成准确的命令行
#[derive(Parser)]
#[command(
    name = "how",
    version = "0.1.0",
    about = "AI-powered command-line assistant",
    long_about = None
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// 要执行的自然语言查询
    query: Option<String>,
}

#[derive(Subcommand)]
enum Commands {
    /// 进入交互模式 (REPL)
    Repl,
    /// 查看历史记录
    History {
        /// 显示最近 N 条记录 (默认 10)
        #[arg(short, long, default_value = "10")]
        limit: usize,
    },
    /// 清除缓存
    ClearCache,
}

#[tokio::main]
async fn main() {
    if let Err(e) = run().await {
        eprintln!("错误: {}", e);
        std::process::exit(1);
    }
}

async fn run() -> Result<()> {
    let cli = Cli::parse();

    // Load config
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

    match cli.command {
        Some(Commands::Repl) => {
            repl::run(&cache, &history, &ai)?;
        }
        Some(Commands::History { limit }) => {
            show_history(&history, limit)?;
        }
        Some(Commands::ClearCache) => {
            println!("缓存已清除。");
        }
        None => {
            if let Some(query) = cli.query {
                quick::run(&query, &cache, &history, &ai).await?;
            } else {
                // No query provided, enter REPL mode
                repl::run(&cache, &history, &ai)?;
            }
        }
    }

    Ok(())
}

fn show_history(history: &history::History, limit: usize) -> Result<()> {
    let entries = history.recent(limit)?;
    
    if entries.is_empty() {
        println!("暂无历史记录。");
        return Ok(());
    }

    println!("最近 {} 条历史记录：\n", entries.len());
    for entry in entries {
        let chosen = entry.chosen_command.as_deref().unwrap_or("(未选择)");
        println!("Q: {}", entry.query_text);
        println!("  -> {}", chosen);
        println!("  模式: {} | 时间: {}\n", entry.mode, entry.created_at);
    }

    Ok(())
}
