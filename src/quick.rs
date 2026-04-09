use crate::ai::AiClient;
use crate::cache::Cache;
use crate::history::History;
use crate::models::CommandCandidate;
use log::info;
use sha2::{Sha256, Digest};
use std::io::{self, Write};

pub async fn run(query: &str, cache: &Cache, history: &History, ai: &AiClient) -> anyhow::Result<()> {
    let query_hash = hash_query(query);

    // Try cache first
    if let Some(entry) = cache.get(&query_hash)? {
        info!("缓存命中");
        println!("{}\n", entry.command);
        println!("📝 说明：{}\n", entry.explanation);
        history.add(query, Some(&entry.command), "quick")?;
        return Ok(());
    }

    // Query AI
    info!("正在查询 AI...");
    io::stdout().flush()?;
    
    let response = ai.query(query).await?;
    let candidates = &response.candidates;

    print_candidates(candidates)?;

    // Save all to cache
    for candidate in candidates {
        cache.insert(&query_hash, query, &candidate.command, &candidate.explanation)?;
    }

    // Get user selection
    print!("\n👉 输入序号选择 (或 Ctrl+C 退出): ");
    io::stdout().flush()?;

    let mut selection = String::new();
    if io::stdin().read_line(&mut selection)? == 0 {
        return Ok(());
    }

    let selection = selection.trim();
    if let Ok(num) = selection.parse::<usize>() {
        if let Some(candidate) = candidates.iter().find(|c| c.index == num) {
            println!("\n{}\n", candidate.command);
            history.add(query, Some(&candidate.command), "quick")?;
            return Ok(());
        }
    }

    info!("无效选择。");
    history.add(query, None, "quick")?;
    Ok(())
}

fn print_candidates(candidates: &[CommandCandidate]) -> io::Result<()> {
    println!("\n💡 候选命令：\n");
    for c in candidates {
        println!("  [{}] {}", c.index, c.command);
        println!("      📝 说明：{}\n", c.explanation);
    }
    Ok(())
}

fn hash_query(query: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(query.as_bytes());
    hex::encode(hasher.finalize())
}
