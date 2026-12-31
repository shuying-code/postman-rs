//! Pure data-transfer objects shared across domain, script, infrastructure, and UI layers.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct ResponseRecord {
    pub status: String,
    pub code: u16,
    pub headers: Vec<(String, String)>,
    pub body: String,
    pub binary: bool,
    /// True when only the first `max_response_bytes` bytes are included.
    pub body_truncated: bool,
    pub elapsed_ms: u128,
    pub final_url: String,
    /// 计时细分（毫秒，尽力而为；部分阶段可能不可用）
    pub dns_ms: Option<u128>,
    pub tcp_ms: Option<u128>,
    pub ttfb_ms: Option<u128>,
    pub download_ms: Option<u128>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub ts: String,
    pub method: String,
    pub url: String,
    pub status: u16,
    pub elapsed_ms: u128,
}

#[derive(Debug, Clone)]
pub struct ScriptTestResult {
    pub name: String,
    pub passed: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct AssertionResult {
    pub name: String,
    pub passed: bool,
    pub detail: String,
}
