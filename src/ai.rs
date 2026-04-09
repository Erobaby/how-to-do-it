use crate::config::Config;
use crate::models::{AiResponse, CommandCandidate};
use log::debug;
use reqwest::Client;
use serde::{Deserialize, Serialize};

pub struct AiClient {
    client: Client,
    base_url: String,
    model: String,
    api_key: String,
}

#[derive(Debug, Serialize)]
struct ChatMessage {
    role: String,
    content: String,
}

#[derive(Debug, Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
    temperature: f32,
}

#[derive(Debug, Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: Message,
}

#[derive(Debug, Deserialize)]
struct Message {
    content: String,
}

impl AiClient {
    pub fn new(config: &Config) -> Self {
        Self {
            client: Client::new(),
            base_url: config.ai.base_url.trim_end_matches('/').to_string(),
            model: config.ai.model.clone(),
            api_key: config.ai.api_key.clone(),
        }
    }

    /// Query AI with a natural language command description
    pub async fn query(&self, query: &str) -> anyhow::Result<AiResponse> {
        let prompt = build_prompt(query);

        let request = ChatRequest {
            model: self.model.clone(),
            messages: vec![
                ChatMessage {
                    role: "system".to_string(),
                    content: SYSTEM_PROMPT.to_string(),
                },
                ChatMessage {
                    role: "user".to_string(),
                    content: prompt,
                },
            ],
            temperature: 0.7,
        };

        let url = format!("{}/chat/completions", self.base_url);

        let response = self
            .client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            anyhow::bail!("AI API error: {} - {}", status, body);
        }

        let chat_response: ChatResponse = response.json().await?;
        
        // Parse the response content as JSON
        let content = chat_response
            .choices
            .first()
            .map(|c| c.message.content.clone())
            .unwrap_or_default();

        debug!("AI response content: {}", content);

        // Remove <thinking>...</thinking> tags if present
        let content = strip_thinking_tags(&content);

        parse_ai_response(&content)
    }
}

const SYSTEM_PROMPT: &str = r#"You are a command-line expert assistant. Given a user's natural language description of what they want to do, generate 3 candidate shell commands that accomplish the task.

Output ONLY a valid JSON array, no markdown, no explanation, no text:
[{"index":1,"command":"ls -la","explanation":"Long format with hidden files"},{"index":2,"command":"ls -lah","explanation":"Human readable sizes"},{"index":3,"command":"find . -maxdepth 1","explanation":"Current directory files only"}]

Rules:
- Output ONLY valid JSON array, no other text before or after
- Always provide exactly 3 candidates numbered 1, 2, 3
- Commands should be practical and commonly available on Linux/macOS
- Explanations should mention what each flag/argument does
- Keep commands accurate and safe (no destructive commands by default)
- If the task could use sudo, mention it in explanation but don't include sudo in the command"#;

fn build_prompt(query: &str) -> String {
    format!(
        "What shell command would do this: \"{}\"\n\nProvide 3 different ways to accomplish this, ranked by preference.",
        query
    )
}

fn strip_thinking_tags(content: &str) -> String {
    let re = regex::Regex::new(r"(?s)<think>.*?</think>").unwrap();
    re.replace_all(content, "").to_string()
}

fn parse_ai_response(content: &str) -> anyhow::Result<AiResponse> {
    // Try multiple strategies to extract JSON
    let json_str = extract_json(content)?;

    let candidates: Vec<CommandCandidate> = serde_json::from_str(&json_str)
        .map_err(|e| anyhow::anyhow!("Failed to parse AI response as JSON: {}\nContent: {}", e, content))?;

    Ok(AiResponse { candidates })
}

fn extract_json(content: &str) -> anyhow::Result<String> {
    let content = content.trim();

    // Strategy 1: Direct parse (already valid JSON)
    if serde_json::from_str::<serde_json::Value>(content).is_ok() {
        return Ok(content.to_string());
    }

    // Strategy 2: Extract from markdown code blocks
    if let Some(start) = content.find("```json") {
        let after_marker = &content[start + 7..];
        if let Some(end) = after_marker.find("```") {
            let json_str = after_marker[..end].trim();
            if serde_json::from_str::<serde_json::Value>(json_str).is_ok() {
                return Ok(json_str.to_string());
            }
        }
    }

    // Strategy 3: Extract from generic code blocks
    if let Some(start) = content.find("```") {
        let after_marker = &content[start + 3..];
        if let Some(end) = after_marker.find("```") {
            let json_str = after_marker[..end].trim();
            if serde_json::from_str::<serde_json::Value>(json_str).is_ok() {
                return Ok(json_str.to_string());
            }
        }
    }

    // Strategy 4: Try to find JSON array pattern
    if let Some(start) = content.find('[') {
        let mut depth = 0;
        for (i, c) in content[start..].chars().enumerate() {
            match c {
                '[' | '{' => depth += 1,
                ']' | '}' => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                let json_str = &content[start..start + i + 1];
                if serde_json::from_str::<serde_json::Value>(json_str).is_ok() {
                    return Ok(json_str.to_string());
                }
                break;
            }
        }
    }

    anyhow::bail!("Could not extract valid JSON from response:\n{}", content)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_response() {
        let json = r#"
        <think>Thinging Content</think>
        ```json
        [
          {"index": 1, "command": "ls -la", "explanation": "Long format with hidden files"},
          {"index": 2, "command": "ls -lah", "explanation": "Human readable sizes"},
          {"index": 3, "command": "find . -maxdepth 1", "explanation": "Current dir only"}
        ]
        ```
        "#;
        
        let response = parse_ai_response(json).unwrap();
        assert_eq!(response.candidates.len(), 3);
        assert_eq!(response.candidates[0].command, "ls -la");
    }
}
