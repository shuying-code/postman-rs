//! Pure data-transfer objects shared across domain, script, infrastructure, and UI layers.（中文说明）
use serde::{Deserialize, Serialize}; // 引入模块 serde::

#[derive(Debug, Clone)] // 派生常用特征实现
pub struct ResponseRecord { // 定义结构体 ResponseRecord
    pub status: String, // 字段/参数 status
    pub code: u16, // 字段/参数 code
    pub headers: Vec<(String, String)>, // 字段/参数 headers
    pub body: String, // 字段/参数 body
    pub binary: bool, // 字段/参数 binary
    /// True when only the first `max_response_bytes` bytes are included.（中文说明：响应）
    pub body_truncated: bool, // 字段/参数 body_truncated
    pub elapsed_ms: u128, // 字段/参数 elapsed_ms
    pub final_url: String, // 字段/参数 final_url
    /// 计时细分（毫秒，尽力而为；部分阶段可能不可用）
    pub dns_ms: Option<u128>, // 字段/参数 dns_ms
    pub tcp_ms: Option<u128>, // 字段/参数 tcp_ms
    pub ttfb_ms: Option<u128>, // 字段/参数 ttfb_ms
    pub download_ms: Option<u128>, // 字段/参数 download_ms
} // 结束代码块

#[derive(Debug, Clone, Serialize, Deserialize)] // 派生常用特征实现
pub struct HistoryEntry { // 定义结构体 HistoryEntry
    pub ts: String, // 字段/参数 ts
    pub method: String, // 字段/参数 method
    pub url: String, // 字段/参数 url
    pub status: u16, // 字段/参数 status
    pub elapsed_ms: u128, // 字段/参数 elapsed_ms
} // 结束代码块

#[derive(Debug, Clone)] // 派生常用特征实现
pub struct ScriptTestResult { // 定义结构体 ScriptTestResult
    pub name: String, // 字段/参数 name
    pub passed: bool, // 字段/参数 passed
    pub error: Option<String>, // 字段/参数 error
} // 结束代码块

#[derive(Debug, Clone)] // 派生常用特征实现
pub struct AssertionResult { // 定义结构体 AssertionResult
    pub name: String, // 字段/参数 name
    pub passed: bool, // 字段/参数 passed
    pub detail: String, // 字段/参数 detail
} // 结束代码块
