use crate::ai::AiClient;
use crate::cache::Cache;
use crate::history::History;
use crate::models::CommandCandidate;
use sha2::{Sha256, Digest};
use std::io::{self, Write};

const PROMPT: &str = "how> ";

pub fn run(cache: &Cache, history: &History, ai: &AiClient) -> anyhow::Result<()> {
    println!("进入交互模式。输入 q 或 exit 退出。\n");

    loop {
        print!("{}", PROMPT);
        io::stdout().flush()?;

        let mut input = String::new();
        if io::stdin().read_line(&mut input)? == 0 {
            println!("\n再见！");
            break;
        }

        let input = input.trim();
        if input.is_empty() {
            continue;
        }

        // Check for exit commands
        if input == "q" || input == "exit" || input == "quit" {
            println!("再见！");
            break;
        }

        // Process the query
        match process_query(input, cache, history, ai).await {
            Ok(true) => break, // User selected an option
            Ok(false) => {}   // Continue
            Err(e) => {
                println!("错误: {}\n", e);
            }
        }
    }

    Ok(())
}

async fn process_query(
    query: &str,
    cache: &Cache,
    history: &History,
    ai: &AiClient,
) -> anyhow::Result<bool> {
    let query_hash = hash_query(query);

    // Try cache first
    if let Some(entry) = cache.get(&query_hash)? {
        println!("\n[缓存命中]\n");
        print_candidates(&[CommandCandidate {
            index: 1,
            command: entry.command,
            explanation: entry.explanation,
        }])?;
        
        history.add(query, Some(&entry.command), "repl")?;
        return Ok(true);
    }

    // Query AI
    print!("\n正在查询 AI...\n");
    let response = ai.query(query).await?;
    let candidates = &response.candidates;

    print_candidates(candidates)?;

    // Save to cache
    for candidate in candidates {
        cache.insert(&query_hash, query, &candidate.command, &candidate.explanation)?;
    }

    // Get user selection
    print!("输入序号选择 (或 Ctrl+C 退出): ");
    io::stdout().flush()?;

    let mut selection = String::new();
    if io::stdin().read_line(&mut selection)? == 0 {
        return Ok(true);
    }

    let selection = selection.trim();
    if let Ok(num) = selection.parse::<usize>() {
        if let Some(candidate) = candidates.iter().find(|c| c.index == num) {
            println!("\n{}\n", candidate.command);
            history.add(query, Some(&candidate.command), "repl")?;
            return Ok(true);
        }
    }

    println!("无效选择，跳过。");
    history.add(query, None, "repl")?;
    Ok(false)
}

fn print_candidates(candidates: &[CommandCandidate]) -> io::Result<()> {
    println!("\n候选命令：\n");
    for c in candidates {
        println!("[{}] {}", c.index, c.command);
        println!("    说明：{}\n", c.explanation);
    }
    Ok(())
}

fn hash_query(query: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(query.as_bytes());
    hex::encode(hasher.finalize())
}
