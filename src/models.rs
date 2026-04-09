use serde::{Deserialize, Serialize};

/// A candidate command returned by AI
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandCandidate {
    /// The command number (1-based)
    pub index: usize,
    /// The actual command string
    pub command: String,
    /// Explanation of what the command does and its flags
    pub explanation: String,
}

/// Response from AI query
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiResponse {
    pub candidates: Vec<CommandCandidate>,
}

/// Cache entry in SQLite
#[derive(Debug, Clone)]
pub struct CacheEntry {
    pub id: i64,
    pub query_hash: String,
    pub query_text: String,
    pub command: String,
    pub explanation: String,
    pub created_at: String,
}

/// History entry in SQLite
#[derive(Debug, Clone)]
pub struct HistoryEntry {
    pub id: i64,
    pub query_text: String,
    pub chosen_command: Option<String>,
    pub mode: String,
    pub created_at: String,
}
