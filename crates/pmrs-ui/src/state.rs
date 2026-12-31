//! UI state, tab/dialog models, `GuiAction` commands, and pure layout/helper functions.（中文说明：辅助方法、状态）
use crate::theme::*; // 引入模块 crate::theme::*
use base64::Engine as _; // 引入模块 base64::Engine as _
use egui::{Color32, RichText, Rounding, Stroke}; // 引入模块 egui::
use pmrs_domain::codegen; // 引入模块 pmrs_domain::codegen
use pmrs_domain::model::{ // 引入模块 pmrs_domain::model::
    Auth, Body, Collection, Event, FileRef, GraphQL, Header, Item, Request, // 构造或分支 Auth
    ResponseExample, TestAssertion, UrlSpec, KV, // 构造或分支 ResponseExample
}; // 结束代码块
use pmrs_domain::{AssertionResult, HistoryEntry, ResponseRecord, ScriptTestResult}; // 引入模块 pmrs_domain::
use std::collections::HashMap; // 引入模块 std::collections::HashMap
use std::path::PathBuf; // 引入模块 std::path::PathBuf
use std::sync::atomic::Ordering; // 引入模块 std::sync::atomic::Ordering

/// Side-effecting commands emitted by `pmrs-ui` and executed by the `pmrs-gui` host.（中文说明）
#[derive(Debug, Clone)] // 派生常用特征实现
pub enum GuiAction { // 定义枚举 GuiAction
    SendActive { tab_idx: usize }, // 构造或分支 SendActive
    CancelTab { tab_idx: usize }, // 构造或分支 CancelTab
    PopulateEventTests { tab_idx: usize, events: Vec<Event> }, // 构造或分支 PopulateEventTests
    SaveActive, // 构造或分支 SaveActive
    SaveResponseToFile { body: String }, // 构造或分支 SaveResponseToFile
    ExportSelected, // 构造或分支 ExportSelected
    ImportNow, // 构造或分支 ImportNow
    RunCurrentCollection, // 构造或分支 RunCurrentCollection
    SaveCodegenToFile, // 构造或分支 SaveCodegenToFile
    SaveCurl { tab_idx: usize }, // 构造或分支 SaveCurl
    ImportCurlToTab, // 构造或分支 ImportCurlToTab
    SendWs, // 构造或分支 SendWs
    RefreshAll, // 构造或分支 RefreshAll
    LoadRequests, // 构造或分支 LoadRequests
    CreateCollection, // 构造或分支 CreateCollection
    DeleteCollection, // 构造或分支 DeleteCollection
    SaveTree, // 构造或分支 SaveTree
    LoadEnv { path: PathBuf }, // 构造或分支 LoadEnv
    SaveEnv, // 构造或分支 SaveEnv
    LoadGlobals, // 构造或分支 LoadGlobals
    SaveGlobals, // 构造或分支 SaveGlobals
    RefreshCookies, // 构造或分支 RefreshCookies
    CookieSet { host: String, name: String, value: String }, // 构造或分支 CookieSet
    CookieDelete { host: String, name: String }, // 构造或分支 CookieDelete
    CookieClear, // 构造或分支 CookieClear
    SaveTheme(usize), // 调用 SaveTheme
} // 结束代码块

pub(crate) fn human_size(n: usize) -> String { // 定义公开函数 human_size
    // 函数 human_size
    let f = n as f64; // 变量 f
    if f < 1024.0 { // 条件判断
        // 条件分支
        format!("{} B", n) // 语句
    } else if f < 1024.0 * 1024.0 { // 否则若满足条件
        // 条件分支
        format!("{:.1} KB", f / 1024.0) // 语句
    } else { // 否则分支
        // 语句
        format!("{:.1} MB", f / 1_048_576.0) // 语句
    } // 块结束
} // 块结束
pub(crate) fn pretty_body(s: &str) -> String { // 定义公开函数 pretty_body
    // 函数 pretty_body
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(s) { // 模式匹配条件分支
        // 条件分支
        if let Ok(p) = serde_json::to_string_pretty(&v) { // 模式匹配条件分支
            // 条件分支
            return p; // 返回
        } // 块结束
    } // 块结束
    s.to_string() // 语句
} // 块结束
pub(crate) fn highlight_json( // 定义公开函数 highlight_json
    ui: &egui::Ui, // 字段/参数 ui
    text: &str, // 字段/参数 text
    wrap_width: f32, // 字段/参数 wrap_width
) -> std::sync::Arc<egui::text::Galley> { // 执行语句
    // 函数 highlight_json
    use egui::text::{LayoutJob, TextFormat}; // 引入依赖
    let font = egui::FontId::monospace(13.0); // 变量 font
    let base = TextFormat { // 绑定变量 base
        // 变量 base
        font_id: font.clone(), // 字段 font_id
        color: text_primary(), // 字段 color
        ..Default::default()   // 语句
    }; // 块结束
    let str_c = Color32::from_rgb(96, 180, 120); // 变量 str_c
    let num_c = Color32::from_rgb(220, 150, 80); // 变量 num_c
    let key_c = Color32::from_rgb(110, 160, 240); // 变量 key_c
    let kw_c = Color32::from_rgb(170, 140, 220); // 变量 kw_c
    let mut job = LayoutJob::default(); // 变量 job
    job.wrap.max_width = wrap_width; // 语句
    let chars: Vec<char> = text.chars().collect(); // 变量 chars
    let mut i = 0usize; // 变量 i
    while i < chars.len() { // 条件循环
        // 循环
        let c = chars[i]; // 变量 c
        if c == '"' { // 条件判断
            // 条件分支
            let start = i; // 变量 start
            i += 1; // 语句
            while i < chars.len() { // 条件循环
                // 循环
                let d = chars[i]; // 变量 d
                i += 1; // 语句
                if d == '\\' { // 条件判断
                    // 条件分支
                    i += 1; // 语句
                    continue; // 语句
                } // 块结束
                if d == '"' { // 条件判断
                    // 条件分支
                    break; // 语句
                } // 块结束
            } // 块结束
            let s: String = chars[start..i.min(chars.len())].iter().collect(); // 变量 s
            let mut j = i; // 变量 j
            while j < chars.len() && chars[j].is_whitespace() { // 条件循环
                // 循环
                j += 1; // 语句
            } // 块结束
            let is_key = j < chars.len() && chars[j] == ':'; // 变量 is_key
            job.append( // 执行语句
                // 语句
                &s,  // 语句
                0.0, // 语句
                TextFormat { // 构造或分支 TextFormat
                    // 语句
                    font_id: font.clone(),                     // 字段 font_id
                    color: if is_key { key_c } else { str_c }, // 字段 color
                    ..Default::default()                       // 语句
                }, // 块结束
            ); // 块结束
        } else if c.is_ascii_digit() // 条件分支
            || (c == '-' && i + 1 < chars.len() && chars[i + 1].is_ascii_digit()) // 执行语句
        // 语句
        { // 开始代码块
            // 语句
            let start = i; // 变量 start
            i += 1; // 语句
            while i < chars.len() // 循环
                && (chars[i].is_ascii_digit() // 语句
                    || matches!(chars[i], '.' | 'e' | 'E' | '+' | '-')) // 执行语句
            // 语句
            { // 开始代码块
                // 语句
                i += 1; // 语句
            } // 块结束
            let s: String = chars[start..i].iter().collect(); // 变量 s
            job.append( // 执行语句
                // 语句
                &s,  // 语句
                0.0, // 语句
                TextFormat { // 构造或分支 TextFormat
                    // 语句
                    font_id: font.clone(), // 字段 font_id
                    color: num_c,          // 字段 color
                    ..Default::default()   // 语句
                }, // 块结束
            ); // 块结束
        } else if c.is_alphabetic() { // 否则若满足条件
            // 条件分支
            let start = i; // 变量 start
            i += 1; // 语句
            while i < chars.len() && chars[i].is_alphabetic() { // 条件循环
                // 循环
                i += 1; // 语句
            } // 块结束
            let s: String = chars[start..i].iter().collect(); // 变量 s
            let color = match s.as_str() { // 绑定变量 color
                // 变量 color
                "true" | "false" | "null" => kw_c, // 匹配分支
                _ => text_primary(),               // 匹配分支
            }; // 块结束
            job.append( // 执行语句
                // 语句
                &s,  // 语句
                0.0, // 语句
                TextFormat { // 构造或分支 TextFormat
                    // 语句
                    font_id: font.clone(), // 字段 font_id
                    color,                 // 语句
                    ..Default::default()   // 语句
                }, // 块结束
            ); // 块结束
        } else { // 否则分支
            // 语句
            let s = c.to_string(); // 变量 s
            i += 1; // 语句
            job.append(&s, 0.0, base.clone()); // 语句
        } // 块结束
    } // 块结束
    ui.fonts(|f| f.layout_job(job)) // 语句
} // 块结束
pub fn parse_query(url: &str) -> Vec<KVRow> { // 定义公开函数 parse_query
    // 函数 parse_query
    let q = url.split_once('?').map(|(_, q)| q).unwrap_or(""); // 变量 q
    q.split('&') // 语句
        .filter(|s| !s.is_empty()) // 语句
        .map(|pair| match pair.split_once('=') { // 映射转换值
            // 语句
            Some((k, v)) => KVRow { // 构造有值选项
                // 匹配分支
                key: k.to_string(),   // 字段 key
                value: v.to_string(), // 字段 value
                ..Default::default()  // 语句
            }, // 块结束
            None => KVRow { // 匹配分支处理
                // 匹配分支
                key: pair.to_string(), // 字段 key
                ..Default::default()   // 语句
            }, // 块结束
        }) // 语句
        .collect() // 语句
} // 块结束

/// 扫描 URL 路径段中的 `:name` 形式的路径变量，返回去重后的变量行。
pub fn detect_path_vars(url: &str) -> Vec<KVRow> { // 定义公开函数 detect_path_vars
    // 函数 detect_path_vars
    let path = url.split(['?', '#']).next().unwrap_or(""); // 变量 path
    let mut out: Vec<KVRow> = Vec::new(); // 变量 out
    for seg in path.split('/') { // 遍历循环
        // 循环
        if let Some(name) = seg.strip_prefix(':') { // 模式匹配条件分支
            // 条件分支
            let name = name.trim(); // 变量 name
            if !name.is_empty() && !out.iter().any(|r| r.key == name) { // 条件判断
                // 条件分支
                out.push(KVRow { // 执行语句
                    // 语句
                    key: name.to_string(), // 字段 key
                    ..Default::default()   // 语句
                }); // 语句
            } // 块结束
        } // 块结束
    } // 块结束
    out // 语句
} // 块结束

pub(crate) fn rebuild_url(tab: &mut Tab) { // 定义公开函数 rebuild_url
    // 函数 rebuild_url
    let base = tab // 变量 base
        .url // 语句
        .split(['?', '#']) // 语句
        .next() // 语句
        .unwrap_or("") // 语句
        .to_string(); // 语句
    let q: Vec<String> = tab // 变量 q
        .params // 语句
        .iter() // 语句
        .filter(|r| !r.disabled && !r.key.trim().is_empty()) // 语句
        .map(|r| { // 映射转换值
            // 语句
            if r.value.is_empty() { // 条件判断
                // 条件分支
                r.key.clone() // 语句
            } else { // 否则分支
                // 语句
                format!("{}={}", r.key, r.value) // 语句
            } // 块结束
        }) // 语句
        .collect(); // 语句
    let mut url = if q.is_empty() { // 声明可变变量 url
        // 变量 url
        base // 语句
    } else { // 否则分支
        // 语句
        format!("{}?{}", base, q.join("&")) // 语句
    }; // 块结束
    if !tab.hash.trim().is_empty() { // 条件判断
        // 条件分支
        url.push('#'); // 语句
        url.push_str(tab.hash.trim().trim_start_matches('#')); // 语句
    } // 块结束
    tab.url = url; // 语句
} // 块结束
  // ---------------------------------------------------------------------------
  // 主题 / 字体
  // ---------------------------------------------------------------------------

#[derive(Clone, Default)] // 语句
pub struct HeaderRow { // 定义结构体 HeaderRow
    // 结构体 HeaderRow
    pub key: String,    // 字段 key
    pub value: String,  // 字段 value
    pub disabled: bool, // 字段 disabled
} // 块结束

/// 表单类请求体的一行（form-data / x-www-form-urlencoded 通用）。
#[derive(Clone, Default)] // 语句
pub struct KVRow { // 定义结构体 KVRow
    // 结构体 KVRow
    pub key: String,    // 字段 key
    pub value: String,  // 字段 value
    pub disabled: bool, // 字段 disabled
    /// form-data 行是否为文件类型（true 时 value 存的是本地文件路径）。
    pub is_file: bool, // 字段 is_file
} // 块结束

pub struct Tab { // 定义结构体 Tab
    // 结构体 Tab
    pub title: String,           // 字段 title
    pub method: String,          // 字段 method
    pub url: String,             // 字段 url
    pub headers: Vec<HeaderRow>, // 字段 headers
    pub body_type: String,       // 字段 body_type
    pub body: String,            // 字段 body
    /// raw 体的子类型：Text / JSON / XML / HTML / JavaScript
    pub raw_lang: String, // 字段 raw_lang
    /// x-www-form-urlencoded 的行
    pub url_rows: Vec<KVRow>, // 字段 url_rows
    /// form-data 的行（支持文本与文件）
    pub form_rows: Vec<KVRow>, // 字段 form_rows
    /// binary 体的本地文件路径
    pub file_path: String, // 字段 file_path
    /// GraphQL 查询与变量
    pub gql_query: String, // 字段 gql_query
    pub gql_vars: String,        // 字段 gql_vars
    pub params: Vec<KVRow>,      // 字段 params
    pub path_rows: Vec<KVRow>,   // 字段 path_rows
    pub hash: String,            // 字段 hash
    pub auth_kind: String,       // 字段 auth_kind
    pub auth_token: String,      // 字段 auth_token
    pub auth_user: String,       // 字段 auth_user
    pub auth_pass: String,       // 字段 auth_pass
    pub auth_key: String,        // 字段 auth_key
    pub auth_value: String,      // 字段 auth_value
    /// OAuth2 参数（grant_type / accessTokenUrl / client_id / client_secret / scope / ...）
    pub oauth2: HashMap<String, String>, // 字段 oauth2
    /// 其他鉴权（oauth1 / awsv4 / jwt / digest / ntlm）的键值参数
    pub auth_extra: Vec<KVRow>, // 字段 auth_extra
    /// 当前标签对应的集合项路径（用于保存/读取 examples）
    pub item_path: Option<Vec<usize>>, // 字段 item_path
    /// 请求级网络设置
    pub req_timeout: String, // 字段 req_timeout
    pub follow_redirects: bool,  // 字段 follow_redirects
    pub proxy: String,           // 字段 proxy
    pub insecure: bool,          // 字段 insecure
    pub client_cert: String,     // 字段 client_cert
    pub client_key: String,      // 字段 client_key
    pub req_subtab: usize,       // 字段 req_subtab
    pub resp_subtab: usize,      // 字段 resp_subtab
    pub pretty: bool,            // 字段 pretty
    pub tests: Vec<TestAssertion>, // 字段 tests
    pub tests_text: String,      // 字段 tests_text
    /// Postman 风格前置脚本（pm.*）
    pub pre_script: String, // 字段 pre_script
    /// Postman 风格测试脚本（pm.test(...)）
    pub test_script: String, // 字段 test_script
    /// 请求描述（保存到集合 item.description）
    pub description: String, // 字段 description
    /// 测试脚本运行后的结果
    pub script_results: Vec<ScriptTestResult>, // 字段/参数 script_results
    pub assertion_results: Vec<AssertionResult>, // 字段/参数 assertion_results
    pub response: Option<ResponseRecord>, // 字段 response
    pub body_view: String,       // 字段 body_view
    pub status: String,          // 字段 status
    pub error: Option<String>,   // 字段 error
    pub inflight: bool,          // 字段 inflight
} // 块结束
impl Tab { // 实现方法或特征
    // 实现
    pub fn new(n: usize) -> Self { // 定义公开函数 new
        // 函数 new
        // 截图/验收用种子（无副作用；仅当设置 PMRS_GUI_DEMO 时生效）。
        let demo = std::env::var("PMRS_GUI_DEMO").is_ok(); // 变量 demo
        Tab { // 构造或分支 Tab
            // 语句
            title: format!("请求 {}", n),        // 字段 title
            method: "GET".into(),                // 字段 method
            url: String::new(),                  // 字段 url
            headers: vec![HeaderRow::default()], // 字段 headers
            body_type: std::env::var("PMRS_GUI_BODYTYPE").unwrap_or_else(|_| "none".into()), // 字段 body_type
            body: String::new(),               // 字段 body
            raw_lang: "JSON".into(),           // 字段 raw_lang
            url_rows: vec![KVRow::default()],  // 字段 url_rows
            form_rows: vec![KVRow::default()], // 字段 form_rows
            file_path: String::new(),          // 字段 file_path
            gql_query: String::new(),          // 字段 gql_query
            gql_vars: String::new(),           // 字段 gql_vars
            params: if demo { // 字段/参数 params
                vec![KVRow::default()] // 执行语句
            } else { // 否则分支
                Vec::new() // 执行语句
            }, // 字段 params
            path_rows: if demo { // 字段/参数 path_rows
                vec![KVRow::default()] // 执行语句
            } else { // 否则分支
                Vec::new() // 执行语句
            }, // 字段 path_rows
            hash: String::new(),               // 字段 hash
            auth_kind: std::env::var("PMRS_GUI_AUTHKIND").unwrap_or_else(|_| "none".into()), // 字段 auth_kind
            auth_token: String::new(), // 字段 auth_token
            auth_user: String::new(),  // 字段 auth_user
            auth_pass: String::new(),  // 字段 auth_pass
            auth_key: String::new(),   // 字段 auth_key
            auth_value: String::new(), // 字段 auth_value
            oauth2: { // 字段/参数 oauth2
                // 语句
                let mut m = HashMap::new(); // 变量 m
                m.insert("grant_type".to_string(), "client_credentials".to_string()); // 语句
                m // 语句
            }, // 块结束
            auth_extra: Vec::new(),    // 字段 auth_extra
            item_path: None,           // 字段 item_path
            req_timeout: String::new(), // 字段 req_timeout
            follow_redirects: true,    // 字段 follow_redirects
            proxy: String::new(),      // 字段 proxy
            insecure: false,           // 字段 insecure
            client_cert: String::new(), // 字段 client_cert
            client_key: String::new(), // 字段 client_key
            req_subtab: std::env::var("PMRS_GUI_REQTAB") // 语句
                .ok() // 语句
                .and_then(|s| s.trim().parse().ok()) // 语句
                .filter(|n| *n < 8) // 语句
                .unwrap_or(2), // 语句
            resp_subtab: 0,            // 字段 resp_subtab
            // 响应体默认自动格式化：内容是 JSON 时自动美化输出（可勾选/取消「美化」切换）
            pretty: true,               // 字段 pretty
            tests: Vec::new(),          // 字段 tests
            tests_text: String::new(),  // 字段 tests_text
            pre_script: String::new(),  // 字段 pre_script
            test_script: String::new(), // 字段 test_script
            description: String::new(), // 字段 description
            script_results: Vec::new(), // 字段/参数 script_results
            assertion_results: Vec::new(), // 字段 script_results
            response: None,             // 字段 response
            body_view: String::new(),   // 字段 body_view
            status: "就绪".into(),      // 字段 status
            error: None,                // 字段 error
            inflight: false,            // 字段 inflight
                   // 字段 rx
        } // 块结束
    } // 块结束
    pub fn build_request(&self) -> Request { // 定义公开函数 build_request
        // 函数 build_request
        let mut headers: Vec<Header> = self // 变量 headers
            .headers // 语句
            .iter() // 语句
            .filter(|h| !h.key.trim().is_empty()) // 语句
            .map(|h| Header { // 映射转换值
                // 语句
                key: h.key.clone(),     // 字段 key
                value: h.value.clone(), // 字段 value
                disabled: h.disabled,   // 字段 disabled
                ..Default::default()    // 语句
            }) // 语句
            .collect(); // 语句
        match self.auth_kind.as_str() { // 模式匹配分支
            // 分支匹配
            "bearer" => { // 匹配分支处理
                // 匹配分支
                if !self.auth_token.trim().is_empty() { // 条件判断
                    // 条件分支
                    headers.push(Header { // 执行语句
                        // 语句
                        key: "Authorization".into(), // 字段 key
                        value: format!("Bearer {}", self.auth_token.trim()), // 字段 value
                        ..Default::default()         // 语句
                    }); // 语句
                } // 块结束
            } // 块结束
            "basic" => { // 匹配分支处理
                // 匹配分支
                if !self.auth_user.is_empty() || !self.auth_pass.is_empty() { // 条件判断
                    // 条件分支
                    let raw = format!("{}:{}", self.auth_user, self.auth_pass); // 变量 raw
                    let enc = base64::engine::general_purpose::STANDARD.encode(raw.as_bytes()); // 变量 enc
                    headers.push(Header { // 执行语句
                        // 语句
                        key: "Authorization".into(),     // 字段 key
                        value: format!("Basic {}", enc), // 字段 value
                        ..Default::default()             // 语句
                    }); // 语句
                } // 块结束
            } // 块结束
            "apikey" => { // 匹配分支处理
                // 匹配分支
                if !self.auth_key.trim().is_empty() { // 条件判断
                    // 条件分支
                    headers.push(Header { // 执行语句
                        // 语句
                        key: self.auth_key.trim().to_string(), // 字段 key
                        value: self.auth_value.clone(),        // 字段 value
                        ..Default::default()                   // 语句
                    }); // 语句
                } // 块结束
            } // 块结束
            _ => {} // 匹配分支
        } // 块结束
        let body = match self.body_type.as_str() { // 绑定变量 body
            // 变量 body
            "" | "none" => None, // 匹配分支
            "raw" => { // 匹配分支处理
                // 匹配分支
                if self.body.trim().is_empty() { // 条件判断
                    // 条件分支
                    None // 语句
                } else { // 否则分支
                    // 语句
                    Some(Body { // 构造有值选项
                        // 调用 Some
                        mode: "raw".into(),           // 字段 mode
                        raw: Some(self.body.clone()), // 字段 raw
                        options: Some(serde_json::json!({ // 语句
                            "raw": { "language": raw_lang_key(&self.raw_lang) } // 语句
                        })), // 语句
                        ..Default::default()          // 语句
                    }) // 语句
                } // 块结束
            } // 块结束
            "x-www-form-urlencoded" => { // 匹配分支处理
                // 匹配分支
                let rows: Vec<KV> = self // 变量 rows
                    .url_rows // 语句
                    .iter() // 语句
                    .filter(|r| !r.key.trim().is_empty()) // 语句
                    .map(|r| KV { // 映射转换值
                        // 语句
                        key: r.key.clone(),     // 字段 key
                        value: r.value.clone(), // 字段 value
                        disabled: r.disabled,   // 字段 disabled
                        ..Default::default()    // 语句
                    }) // 语句
                    .collect(); // 语句
                if rows.is_empty() { // 条件判断
                    // 条件分支
                    None // 语句
                } else { // 否则分支
                    // 语句
                    Some(Body { // 构造有值选项
                        // 调用 Some
                        mode: "urlencoded".into(), // 字段 mode
                        urlencoded: rows,          // 字段 urlencoded
                        ..Default::default()       // 语句
                    }) // 语句
                } // 块结束
            } // 块结束
            "form-data" => { // 匹配分支处理
                // 匹配分支
                let rows: Vec<KV> = self // 变量 rows
                    .form_rows // 语句
                    .iter() // 语句
                    .filter(|r| !r.key.trim().is_empty()) // 语句
                    .map(|r| KV { // 映射转换值
                        // 语句
                        key: r.key.clone(), // 字段 key
                        value: if r.is_file { // 字段/参数 value
                            // 语句
                            String::new() // 调用 new
                        } else { // 否则分支
                            // 语句
                            r.value.clone() // 语句
                        }, // 块结束
                        typ: Some(if r.is_file { // 字段/参数 typ
                            "file".into() // 执行语句
                        } else { // 否则分支
                            "text".into() // 执行语句
                        }), // 字段 typ
                        src: if r.is_file { // 字段/参数 src
                            // 语句
                            Some(serde_json::Value::String(r.value.clone())) // 调用 Some
                        } else { // 否则分支
                            // 语句
                            None // 语句
                        }, // 块结束
                        disabled: r.disabled, // 字段 disabled
                    }) // 语句
                    .collect(); // 语句
                if rows.is_empty() { // 条件判断
                    // 条件分支
                    None // 语句
                } else { // 否则分支
                    // 语句
                    Some(Body { // 构造有值选项
                        // 调用 Some
                        mode: "formdata".into(), // 字段 mode
                        formdata: rows,          // 字段 formdata
                        ..Default::default()     // 语句
                    }) // 语句
                } // 块结束
            } // 块结束
            "binary" => { // 匹配分支处理
                // 匹配分支
                if self.file_path.trim().is_empty() { // 条件判断
                    // 条件分支
                    None // 语句
                } else { // 否则分支
                    // 语句
                    Some(Body { // 构造有值选项
                        // 调用 Some
                        mode: "file".into(), // 字段 mode
                        file: Some(FileRef { // 字段/参数 file
                            // 语句
                            src: Some(self.file_path.clone()), // 字段 src
                            content: None,                     // 字段 content
                        }), // 语句
                        ..Default::default()  // 语句
                    }) // 语句
                } // 块结束
            } // 块结束
            "graphql" => Some(Body { // 匹配分支处理
                // 匹配分支
                mode: "graphql".into(), // 字段 mode
                graphql: Some(GraphQL { // 字段/参数 graphql
                    // 语句
                    query: self.gql_query.clone(),    // 字段 query
                    variables: self.gql_vars.clone(), // 字段 variables
                }), // 语句
                ..Default::default()    // 语句
            }), // 语句
            _ => None,           // 匹配分支
        }; // 块结束
        Request { // 构造或分支 Request
            // 语句
            method: self.method.clone(), // 字段 method
            url: UrlSpec { // 字段/参数 url
                // 语句
                raw: self.url.clone(), // 字段 raw
                query: self // 语句
                    .params // 语句
                    .iter() // 语句
                    .filter(|r| !r.key.trim().is_empty()) // 语句
                    .map(|r| KV { // 映射转换值
                        // 语句
                        key: r.key.clone(),     // 字段 key
                        value: r.value.clone(), // 字段 value
                        disabled: r.disabled,   // 字段 disabled
                        ..Default::default()    // 语句
                    }) // 语句
                    .collect(), // 语句
                variable: self // 语句
                    .path_rows // 语句
                    .iter() // 语句
                    .filter(|r| !r.key.trim().is_empty()) // 语句
                    .map(|r| KV { // 映射转换值
                        // 语句
                        key: r.key.clone(),     // 字段 key
                        value: r.value.clone(), // 字段 value
                        disabled: r.disabled,   // 字段 disabled
                        ..Default::default()    // 语句
                    }) // 语句
                    .collect(), // 语句
                hash: if self.hash.trim().is_empty() { // 字段/参数 hash
                    // 语句
                    None // 语句
                } else { // 否则分支
                    // 语句
                    Some(self.hash.trim().to_string()) // 调用 Some
                }, // 块结束
                ..Default::default()   // 语句
            }, // 块结束
            header: headers,             // 字段 header
            body,                        // 语句
            auth: self.build_auth(),     // 字段 auth
            ..Default::default()         // 语句
        } // 块结束
    } // 块结束
    /// 构造 Postman 兼容的 Auth 对象（目前仅 oauth2 需要交给引擎处理取 token；
    /// bearer/basic/apikey 已在 header 中直接生成）。
    fn build_auth(&self) -> Option<Auth> { // 定义函数 build_auth
        // 函数 build_auth
        if self.auth_kind == "oauth2" { // 条件判断
            // 条件分支
            let mut arr = Vec::new(); // 变量 arr
            for (k, v) in &self.oauth2 { // 遍历循环
                // 循环
                if !v.trim().is_empty() { // 条件判断
                    // 条件分支
                    arr.push(serde_json::json!({ "key": k, "value": v })); // 语句
                } // 块结束
            } // 块结束
            let mut extra = serde_json::Map::new(); // 变量 extra
            extra.insert("oauth2".into(), serde_json::Value::Array(arr)); // 语句
            return Some(Auth { // 返回结果
                // 返回
                kind: "oauth2".into(), // 字段 kind
                extra,                 // 语句
                ..Default::default()   // 语句
            }); // 语句
        } // 块结束
        if matches!( // 条件判断
            // 条件分支
            self.auth_kind.as_str(),                        // 语句
            "oauth1" | "awsv4" | "jwt" | "digest" | "ntlm"  // 语句
        ) { // 执行语句
            // 语句
            let arr: Vec<serde_json::Value> = self // 变量 arr
                .auth_extra // 语句
                .iter() // 语句
                .filter(|r| !r.key.trim().is_empty()) // 语句
                .map(|r| serde_json::json!({ "key": r.key, "value": r.value })) // 语句
                .collect(); // 语句
            let mut extra = serde_json::Map::new(); // 变量 extra
            extra.insert(self.auth_kind.clone(), serde_json::Value::Array(arr)); // 语句
            return Some(Auth { // 返回结果
                // 返回
                kind: self.auth_kind.clone(), // 字段 kind
                extra,                        // 语句
                ..Default::default()          // 语句
            }); // 语句
        } // 块结束
        None // 语句
    } // 块结束
} // 块结束

pub struct GuiApp { // 定义结构体 GuiApp
    // 结构体 GuiApp
    pub tabs: Vec<Tab>,                                   // 字段 tabs
    pub active: usize,                                    // 字段 active
    pub coll_files: Vec<PathBuf>,                         // 字段 coll_files
    pub coll_sel: usize,                                  // 字段 coll_sel
    pub requests: Vec<(String, Request, Option<String>)>, // 字段 requests
    pub tree: Option<Collection>,                         // 字段 tree
    pub tree_file: Option<PathBuf>,                       // 字段 tree_file
    pub coll_new_name: String,                            // 字段 coll_new_name
    pub folder_name: String,                              // 字段 folder_name
    pub rename_path: Option<Vec<usize>>,                  // 字段 rename_path
    pub rename_text: String,                              // 字段 rename_text
    pub env_files: Vec<PathBuf>,                          // 字段 env_files
    pub env_sel: usize,                                   // 字段 env_sel
    pub history: Vec<HistoryEntry>,              // 字段 history
    pub hist_search: String,                              // 字段 hist_search
    pub timeout: u64,                                     // 字段 timeout
    pub top_search: String,                               // 字段 top_search
    pub side_search: String,                              // 字段 side_search
    pub sidebar_section: usize,                           // 字段 sidebar_section
    pub save_coll_name: String,                           // 字段 save_coll_name
    pub save_req_name: String,                            // 字段 save_req_name
    pub export_path: String,                              // 字段 export_path
    pub message: String,                                  // 字段 message
    pub theme: usize,                                     // 字段 theme
    /// 左侧栏宽度（像素）。用固定宽度绘制，避免 SidePanel 记忆内容溢出导致的无限增长。
    pub side_w: f32, // 字段 side_w
    pub follow_system: bool,                              // 字段 follow_system
    pub accent_hex: String,                               // 字段 accent_hex
    pub env_edit: Vec<(String, String)>,                  // 字段 env_edit
    pub env_loaded_for: String,                           // 字段 env_loaded_for
    pub import_path: String,                              // 字段 import_path
    pub import_format: String,                            // 字段 import_format
    /// 从 cURL 粘贴导入的输入内容
    pub curl_input: String, // 字段 curl_input
    pub run_iterations: u64,                              // 字段 run_iterations
    pub run_result: String,                               // 字段 run_result
    pub run_bail: bool,                                   // 字段 run_bail
    pub run_inflight: bool,                               // 字段 run_inflight
    pub codegen_lang: String,                             // 字段 codegen_lang
    pub codegen_out: String,                              // 字段 codegen_out
    // WebSocket 协议工作台
    pub ws_url: String,                                             // 字段 ws_url
    pub ws_headers: String,                                         // 字段 ws_headers
    pub ws_subprotocol: String,                                     // 字段 ws_subprotocol
    pub ws_send: String,                                            // 字段 ws_send
    pub ws_listen: u64,                                             // 字段 ws_listen
    pub ws_wait_ms: u64,                                            // 字段 ws_wait_ms
    pub ws_binary: bool,                                            // 字段 ws_binary
    pub ws_log: String,                                             // 字段 ws_log
    pub ws_busy: bool,                                              // 字段 ws_busy
    /// 响应"保存到文件"的目标路径（留空则用默认 downloads/）
    pub resp_save_path: String, // 字段 resp_save_path
    /// 全局变量编辑缓冲
    pub globals_edit: Vec<(String, String)>, // 字段 globals_edit
    pub globals_loaded: bool,                                       // 字段 globals_loaded
    /// Cookie 管理器新增输入
    pub cookie_new_host: String,       // 字段 cookie_new_host
    pub cookie_new_kv: String,                                      // 字段 cookie_new_kv
    /// 控制台日志（请求/响应/脚本）
    pub console: Vec<String>,   // 字段 console
    /// 待确认的删除/破坏性操作（确认弹窗）
    pub pending_delete: Option<PendingDelete>, // 字段 pending_delete
    /// 新建请求对话框状态
    pub new_req_dialog: bool,             // 字段 new_req_dialog
    pub new_req_name: String,                                       // 字段 new_req_name
    pub new_req_method: String,                                     // 字段 new_req_method
    /// cURL 导入弹窗是否打开（由 URL 栏 cURL 按钮的菜单触发）
    pub curl_import_open: bool, // 字段 curl_import_open
    /// 正在重命名的请求标签索引
    pub renaming_tab: Option<usize>, // 字段 renaming_tab
    /// 标签重命名输入框内容
    pub rename_tab_text: String,        // 字段 rename_tab_text
    /// 标签重命名输入框是否需要自动聚焦（一次性）
    pub rename_tab_focus: bool, // 字段/参数 rename_tab_focus
    pub cookies_snapshot: Vec<(String, String, String)>, // 字段/参数 cookies_snapshot
    pub pending_actions: Vec<GuiAction>, // 字段/参数 pending_actions
} // 块结束

/// 需要二次确认的删除/破坏性操作。
#[derive(Clone)] // 语句
pub enum PendingDelete { // 定义枚举 PendingDelete
    // 枚举 PendingDelete
    Collection { name: String },                 // 语句
    TreeItem { path: Vec<usize>, name: String }, // 语句
    Tab { idx: usize, title: String },           // 语句
    EnvVar { idx: usize, key: String },          // 语句
    GlobalVar { idx: usize, key: String },       // 语句
} // 块结束

impl PendingDelete { // 实现方法或特征
    // 实现
    fn description(&self) -> String { // 定义函数 description
        // 函数 description
        match self { // 模式匹配分支
            // 分支匹配
            PendingDelete::Collection { name } => { // 匹配分支处理
                format!("确定删除集合「{}」？此操作不可恢复。", name) // 格式化字符串
            } // 匹配分支
            PendingDelete::TreeItem { name, .. } => { // 匹配分支处理
                // 匹配分支
                format!("确定删除请求/文件夹「{}」？此操作不可恢复。", name) // 语句
            } // 块结束
            PendingDelete::Tab { title, .. } => { // 匹配分支处理
                format!("确定关闭标签「{}」？未保存的改动将丢失。", title) // 格式化字符串
            } // 匹配分支
            PendingDelete::EnvVar { key, .. } => format!( // 匹配分支处理
                // 匹配分支
                "确定删除环境变量「{}」？确认后记得点“保存环境”。", // 语句
                if key.trim().is_empty() { // 条件判断
                    "(空键)" // 执行语句
                } else { // 否则分支
                    key // 执行语句
                }  // 条件分支
            ), // 语句
            PendingDelete::GlobalVar { key, .. } => format!( // 匹配分支处理
                // 匹配分支
                "确定删除全局变量「{}」？确认后记得点“保存全局变量”。", // 语句
                if key.trim().is_empty() { // 条件判断
                    "(空键)" // 执行语句
                } else { // 否则分支
                    key // 执行语句
                }  // 条件分支
            ), // 语句
        } // 块结束
    } // 块结束
} // 块结束


impl GuiApp { // 实现方法或特征

    pub fn push_action(&mut self, action: GuiAction) { // 定义公开函数 push_action
        self.pending_actions.push(action); // 执行语句
    } // 结束代码块

    pub fn drain_actions(&mut self) -> Vec<GuiAction> { // 定义公开函数 drain_actions
        std::mem::take(&mut self.pending_actions) // 字段/参数 std
    } // 结束代码块

    pub fn generate_code(&mut self) { // 定义公开函数 generate_code
        let req = self.tabs[self.active].build_request(); // 绑定变量 req
        match codegen::generate(&req, &self.codegen_lang) { // 模式匹配分支
            Ok(code) => self.codegen_out = code, // 返回成功结果
            Err(e) => self.codegen_out = format!("生成失败：{}", e), // 返回错误结果
        } // 结束代码块
    } // 结束代码块

    /// Render a single frame of the entire UI and enqueue any backend actions.（中文说明：渲染、帧）
    pub fn render(&mut self, ctx: &egui::Context) { // 定义公开函数 render
        // 跟随系统：按操作系统深浅色偏好选择内置的浅色/深色主题。
        if self.follow_system { // 条件判断
            let idx = match ctx.system_theme() { // 绑定变量 idx
                Some(egui::Theme::Dark) => 1, // 构造有值选项
                Some(egui::Theme::Light) => 0, // 构造有值选项
                None => { // 匹配分支处理
                    if ctx.style().visuals.dark_mode { // 条件判断
                        1 // 执行语句
                    } else { // 否则分支
                        0 // 执行语句
                    } // 结束代码块
                } // 结束代码块
            }; // 结束代码块
            if THEME.load(Ordering::Relaxed) != idx { // 条件判断
                THEME.store(idx, Ordering::Relaxed); // 执行语句
            } // 结束代码块
        } // 结束代码块
        install_style(ctx); // 调用 install_style
        // 键盘快捷键（Ctrl/Cmd 组合）
        let (k_send, k_save, k_new, k_close) = ctx.input(|i| { // 解构绑定变量
            let cmd = i.modifiers.command; // 绑定变量 cmd
            ( // 开始代码块
                cmd && i.key_pressed(egui::Key::Enter), // 执行语句
                cmd && i.key_pressed(egui::Key::S), // 执行语句
                cmd && i.key_pressed(egui::Key::N), // 执行语句
                cmd && i.key_pressed(egui::Key::W), // 执行语句
            ) // 结束代码块
        }); // 结束代码块
        if k_new { // 条件判断
            self.open_new_request_dialog(); // 调用 open_new_request_dialog
        } // 结束代码块
        if k_close && self.tabs.len() > 1 { // 条件判断
            let idx = self.active; // 绑定变量 idx
            self.pending_delete = Some(PendingDelete::Tab { // 赋值 self.pending_delete
                idx, // 传入或列举 idx
                title: self.tabs[idx].title.clone(), // 字段/参数 title
            }); // 结束代码块
        } // 结束代码块
        if k_save { // 条件判断
            self.push_action(GuiAction::SaveActive); // 调用 push_action
        } // 结束代码块
        if k_send { // 条件判断
            self.push_action(GuiAction::SendActive { tab_idx: self.active }); // 调用 push_action
        } // 结束代码块
        if self.tabs.iter().any(|t| t.inflight) { // 条件判断
            ctx.request_repaint_after(std::time::Duration::from_millis(120)); // 执行语句
        } // 结束代码块
        if self.run_inflight { // 条件判断
            ctx.request_repaint_after(std::time::Duration::from_millis(200)); // 执行语句
        } // 结束代码块
        if self.ws_busy { // 条件判断
            ctx.request_repaint_after(std::time::Duration::from_millis(200)); // 执行语句
        } // 结束代码块
        self.ui_topbar(ctx); // 调用 ui_topbar
        self.ui_sidebar(ctx); // 调用 ui_sidebar
        self.ui_main(ctx); // 调用 ui_main
        self.show_new_request_dialog(ctx); // 调用 show_new_request_dialog
        self.show_confirm_dialog(ctx); // 调用 show_confirm_dialog
        self.show_curl_import_dialog(ctx); // 调用 show_curl_import_dialog
    } // 结束代码块

    pub fn new(ctx: &egui::Context, theme_idx: usize) -> Self { // 定义公开函数 new
        install_fonts(ctx); // 调用 install_fonts
        apply_theme(ctx, theme_idx); // 调用 apply_theme
        let mut app = GuiApp { // 声明可变变量 app
            // 变量 app
            tabs: vec![Tab::new(1)],      // 字段 tabs
            active: 0,                    // 字段 active
            coll_files: Vec::new(),       // 字段 coll_files
            coll_sel: 0,                  // 字段 coll_sel
            requests: Vec::new(),         // 字段 requests
            tree: None,                   // 字段 tree
            tree_file: None,              // 字段 tree_file
            coll_new_name: String::new(), // 字段 coll_new_name
            folder_name: String::new(),   // 字段 folder_name
            rename_path: None,            // 字段 rename_path
            rename_text: String::new(),   // 字段 rename_text
            env_files: Vec::new(),        // 字段 env_files
            env_sel: 0,                   // 字段 env_sel
            history: Vec::new(),          // 字段 history
            hist_search: String::new(),   // 字段 hist_search
            timeout: 30,                  // 字段 timeout
            top_search: String::new(),    // 字段 top_search
            side_search: String::new(),   // 字段 side_search
            sidebar_section: std::env::var("PMRS_GUI_SIDEBAR") // 语句
                .ok() // 语句
                .and_then(|s| s.trim().parse().ok()) // 语句
                .filter(|n| *n <= 5) // 语句
                .unwrap_or(0), // 语句
            save_coll_name: String::new(), // 字段 save_coll_name
            save_req_name: String::new(), // 字段 save_req_name
            export_path: String::new(),   // 字段 export_path
            message: String::new(),       // 字段 message
            theme: theme_idx,             // 字段 theme
            side_w: 320.0,                // 字段 side_w
            follow_system: false,         // 字段 follow_system
            accent_hex: String::new(),    // 字段 accent_hex
            env_edit: Vec::new(),         // 字段 env_edit
            env_loaded_for: String::new(), // 字段 env_loaded_for
            import_path: String::new(),   // 字段 import_path
            import_format: "postman".into(), // 字段 import_format
            curl_input: String::new(),    // 字段 curl_input
            run_iterations: 1,            // 字段 run_iterations
            run_result: String::new(),    // 字段 run_result
            run_bail: false,              // 字段 run_bail
            run_inflight: false,          // 字段 run_inflight
            codegen_lang: "curl".into(),  // 字段 codegen_lang
            codegen_out: String::new(),   // 字段 codegen_out
            ws_url: "wss://echo.websocket.events".into(), // 字段 ws_url
            ws_headers: String::new(),    // 字段 ws_headers
            ws_subprotocol: String::new(), // 字段 ws_subprotocol
            ws_send: String::new(),       // 字段 ws_send
            ws_listen: 1,                 // 字段 ws_listen
            ws_wait_ms: 3000,             // 字段 ws_wait_ms
            ws_binary: false,             // 字段 ws_binary
            ws_log: String::new(),        // 字段 ws_log
            ws_busy: false,               // 字段 ws_busy
            resp_save_path: String::new(), // 字段 resp_save_path
            globals_edit: Vec::new(),     // 字段 globals_edit
            globals_loaded: false,        // 字段 globals_loaded
            cookie_new_host: String::new(), // 字段 cookie_new_host
            cookie_new_kv: String::new(), // 字段 cookie_new_kv
            console: Vec::new(),          // 字段 console
            pending_delete: None,         // 字段 pending_delete
            new_req_dialog: false,        // 字段 new_req_dialog
            new_req_name: String::new(),  // 字段 new_req_name
            new_req_method: "GET".into(), // 字段 new_req_method
            curl_import_open: false,      // 字段 curl_import_open
            renaming_tab: None,           // 字段 renaming_tab
            rename_tab_text: String::new(), // 字段 rename_tab_text
            rename_tab_focus: false, // 字段/参数 rename_tab_focus
            cookies_snapshot: Vec::new(), // 字段/参数 cookies_snapshot
            pending_actions: Vec::new(), // 字段/参数 pending_actions
        }; // 块结束
        app.push_action(GuiAction::RefreshAll); // 执行语句
        app.push_action(GuiAction::RefreshCookies); // 执行语句
        app // 语句
    } // 块结束
    pub(crate) fn apply_request_to_active(&mut self, idx: usize) { // 定义公开函数 apply_request_to_active
        // 函数 apply_request_to_active
        if let Some((name, req, desc)) = self.requests.get(idx).cloned() { // 模式匹配条件分支
            // 条件分支
            let tab = &mut self.tabs[self.active]; // 变量 tab
            tab.title = short_title(&name); // 语句
            tab.description = desc.unwrap_or_default(); // 语句
            tab.method = req.method.clone(); // 语句
            tab.url = if req.url.raw.trim().is_empty() { // 赋值 tab.url
                // 语句
                req.url.effective_url() // 语句
            } else { // 否则分支
                // 语句
                req.url.raw.clone() // 语句
            }; // 块结束
            tab.params = if req.url.query.is_empty() { // 赋值 tab.params
                // 语句
                parse_query(&tab.url) // 调用 parse_query
            } else { // 否则分支
                // 语句
                req.url // 语句
                    .query // 语句
                    .iter() // 语句
                    .map(|kv| KVRow { // 映射转换值
                        // 语句
                        key: kv.key.clone(),     // 字段 key
                        value: kv.value.clone(), // 字段 value
                        disabled: kv.disabled,   // 字段 disabled
                        is_file: false,          // 字段 is_file
                    }) // 语句
                    .collect() // 语句
            }; // 块结束
            tab.hash = req.url.hash.clone().unwrap_or_default(); // 语句
            tab.path_rows = if req.url.variable.is_empty() { // 赋值 tab.path_rows
                // 语句
                detect_path_vars(&tab.url) // 调用 detect_path_vars
            } else { // 否则分支
                // 语句
                req.url // 语句
                    .variable // 语句
                    .iter() // 语句
                    .map(|kv| KVRow { // 映射转换值
                        // 语句
                        key: kv.key.clone(),     // 字段 key
                        value: kv.value.clone(), // 字段 value
                        disabled: kv.disabled,   // 字段 disabled
                        is_file: false,          // 字段 is_file
                    }) // 语句
                    .collect() // 语句
            }; // 块结束
            tab.headers = req // 语句
                .header // 语句
                .iter() // 语句
                .map(|h| HeaderRow { // 映射转换值
                    // 语句
                    key: h.key.clone(),     // 字段 key
                    value: h.value.clone(), // 字段 value
                    disabled: h.disabled,   // 字段 disabled
                }) // 语句
                .collect(); // 语句
            if tab.headers.is_empty() { // 条件判断
                // 条件分支
                tab.headers.push(HeaderRow::default()); // 语句
            } // 块结束
              // 还原授权信息
            tab.auth_kind = "none".into(); // 语句
            tab.auth_token.clear(); // 语句
            tab.auth_user.clear(); // 语句
            tab.auth_pass.clear(); // 语句
            tab.auth_key.clear(); // 语句
            tab.auth_value.clear(); // 语句
            tab.oauth2.clear(); // 语句
            tab.oauth2 // 语句
                .insert("grant_type".into(), "client_credentials".into()); // 语句
            tab.auth_extra.clear(); // 语句
            if let Some(a) = &req.auth { // 模式匹配条件分支
                // 条件分支
                match a.kind.as_str() { // 模式匹配分支
                    // 分支匹配
                    "bearer" => { // 匹配分支处理
                        // 匹配分支
                        tab.auth_kind = "bearer".into(); // 语句
                        tab.auth_token = a.bearer_token().unwrap_or("").to_string(); // 赋值 tab.auth_token
                        // 语句
                    } // 块结束
                    "basic" => { // 匹配分支处理
                        // 匹配分支
                        tab.auth_kind = "basic".into(); // 语句
                        tab.auth_user = a.basic_user().unwrap_or("").to_string(); // 语句
                        tab.auth_pass = a.basic_pass().unwrap_or("").to_string(); // 赋值 tab.auth_pass
                        // 语句
                    } // 块结束
                    "apikey" => { // 匹配分支处理
                        // 匹配分支
                        tab.auth_kind = "apikey".into(); // 语句
                        tab.auth_key = a.apikey_key().unwrap_or("").to_string(); // 语句
                        tab.auth_value = a.apikey_value().unwrap_or("").to_string(); // 赋值 tab.auth_value
                        // 语句
                    } // 块结束
                    "oauth2" => { // 匹配分支处理
                        // 匹配分支
                        tab.auth_kind = "oauth2".into(); // 语句
                        for (k, v) in a.oauth2_params() { // 遍历循环
                            // 循环
                            tab.oauth2.insert(k, v); // 语句
                        } // 块结束
                    } // 块结束
                    k @ ("oauth1" | "awsv4" | "jwt" | "digest" | "ntlm") => { // 匹配分支处理
                        // 匹配分支
                        tab.auth_kind = k.to_string(); // 语句
                        if let Some(serde_json::Value::Array(arr)) = a.extra.get(k) { // 模式匹配条件分支
                            // 条件分支
                            for it in arr { // 遍历循环
                                // 循环
                                let key = it // 变量 key
                                    .get("key") // 语句
                                    .and_then(|x| x.as_str()) // 语句
                                    .unwrap_or("") // 语句
                                    .to_string(); // 语句
                                let value = it // 变量 value
                                    .get("value") // 语句
                                    .map(|v| { // 映射转换值
                                        // 语句
                                        v.as_str() // 语句
                                            .map(|s| s.to_string()) // 语句
                                            .unwrap_or_else(|| v.to_string()) // 语句
                                    }) // 语句
                                    .unwrap_or_default(); // 语句
                                tab.auth_extra.push(KVRow { // 执行语句
                                    // 语句
                                    key,                  // 语句
                                    value,                // 语句
                                    ..Default::default()  // 语句
                                }); // 语句
                            } // 块结束
                        } // 块结束
                    } // 块结束
                    _ => {} // 匹配分支
                } // 块结束
            } // 块结束
            tab.body.clear(); // 语句
            tab.url_rows = vec![KVRow::default()]; // 语句
            tab.form_rows = vec![KVRow::default()]; // 语句
            tab.file_path.clear(); // 语句
            tab.gql_query.clear(); // 语句
            tab.gql_vars.clear(); // 语句
            tab.body_type = "none".into(); // 语句
            if let Some(b) = &req.body { // 模式匹配条件分支
                // 条件分支
                match b.mode.as_str() { // 模式匹配分支
                    // 分支匹配
                    "raw" => { // 匹配分支处理
                        // 匹配分支
                        tab.body_type = "raw".into(); // 语句
                        tab.body = b.raw.clone().unwrap_or_default(); // 语句
                        let lang = b // 变量 lang
                            .options // 语句
                            .as_ref() // 语句
                            .and_then(|o| o.get("raw")) // 语句
                            .and_then(|r| r.get("language")) // 语句
                            .and_then(|l| l.as_str()) // 语句
                            .unwrap_or("json"); // 语句
                        tab.raw_lang = raw_lang_label(lang).to_string(); // 语句
                    } // 块结束
                    "urlencoded" => { // 匹配分支处理
                        // 匹配分支
                        tab.body_type = "x-www-form-urlencoded".into(); // 语句
                        tab.url_rows = b // 语句
                            .urlencoded // 语句
                            .iter() // 语句
                            .map(|kv| KVRow { // 映射转换值
                                // 语句
                                key: kv.key.clone(),     // 字段 key
                                value: kv.value.clone(), // 字段 value
                                disabled: kv.disabled,   // 字段 disabled
                                is_file: false,          // 字段 is_file
                            }) // 语句
                            .collect(); // 语句
                        if tab.url_rows.is_empty() { // 条件判断
                            // 条件分支
                            tab.url_rows.push(KVRow::default()); // 语句
                        } // 块结束
                    } // 块结束
                    "formdata" => { // 匹配分支处理
                        // 匹配分支
                        tab.body_type = "form-data".into(); // 语句
                        tab.form_rows = b // 语句
                            .formdata // 语句
                            .iter() // 语句
                            .map(|kv| { // 映射转换值
                                // 语句
                                let is_file = kv // 变量 is_file
                                    .typ // 语句
                                    .as_deref() // 语句
                                    .map(|t| t.eq_ignore_ascii_case("file")) // 语句
                                    .unwrap_or(false); // 语句
                                let value = if is_file { // 绑定变量 value
                                    // 变量 value
                                    kv.src // 语句
                                        .as_ref() // 语句
                                        .and_then(|v| v.as_str()) // 语句
                                        .unwrap_or("") // 语句
                                        .to_string() // 语句
                                } else { // 否则分支
                                    // 语句
                                    kv.value.clone() // 语句
                                }; // 块结束
                                KVRow { // 构造或分支 KVRow
                                    // 语句
                                    key: kv.key.clone(),   // 字段 key
                                    value,                 // 语句
                                    disabled: kv.disabled, // 字段 disabled
                                    is_file,               // 语句
                                } // 块结束
                            }) // 语句
                            .collect(); // 语句
                        if tab.form_rows.is_empty() { // 条件判断
                            // 条件分支
                            tab.form_rows.push(KVRow::default()); // 语句
                        } // 块结束
                    } // 块结束
                    "file" => { // 匹配分支处理
                        // 匹配分支
                        tab.body_type = "binary".into(); // 语句
                        tab.file_path = b // 语句
                            .file // 语句
                            .as_ref() // 语句
                            .and_then(|f| f.src.clone()) // 语句
                            .unwrap_or_default(); // 语句
                    } // 块结束
                    "graphql" => { // 匹配分支处理
                        // 匹配分支
                        tab.body_type = "graphql".into(); // 语句
                        if let Some(g) = &b.graphql { // 模式匹配条件分支
                            // 条件分支
                            tab.gql_query = g.query.clone(); // 语句
                            tab.gql_vars = g.variables.clone(); // 语句
                        } // 块结束
                    } // 块结束
                    _ => {} // 匹配分支
                } // 块结束
            } // 块结束
            tab.tests = req.tests.clone(); // 语句
            if !req.event.is_empty() { // 条件判断
                self.pending_actions.push(GuiAction::PopulateEventTests { // 执行语句
                    tab_idx: self.active, // 字段/参数 tab_idx
                    events: req.event.clone(), // 字段/参数 events
                }); // 结束代码块
            } // 结束代码块
            tab.tests_text = serde_json::to_string_pretty(&tab.tests).unwrap_or_default(); // 语句
            self.message = format!("已载入请求：{}", name); // 语句
        } // 块结束
    } // 块结束

    /// 打开“新建请求”对话框。
    pub(crate) fn open_new_request_dialog(&mut self) { // 定义公开函数 open_new_request_dialog
        // 函数 open_new_request_dialog
        let n = self.tabs.len() + 1; // 变量 n
        self.new_req_name = format!("新建请求 {}", n); // 语句
        self.new_req_method = "GET".into(); // 语句
        self.new_req_dialog = true; // 语句
    } // 块结束

    /// 按对话框内容创建新请求标签。
    pub(crate) fn create_request_from_dialog(&mut self) { // 定义公开函数 create_request_from_dialog
        // 函数 create_request_from_dialog
        let mut tab = Tab::new(self.tabs.len() + 1); // 变量 tab
        let name = self.new_req_name.trim().to_string(); // 变量 name
        if !name.is_empty() { // 条件判断
            // 条件分支
            tab.title = name; // 语句
        } // 块结束
        let method = self.new_req_method.clone(); // 变量 method
        tab.method = method.clone(); // 语句
        tab.headers = Self::default_headers_for(&method); // 语句
        if matches!(method.to_uppercase().as_str(), "POST" | "PUT" | "PATCH") { // 条件判断
            // 条件分支
            tab.body_type = "json".into(); // 语句
        } // 块结束
        self.tabs.push(tab); // 语句
        self.active = self.tabs.len() - 1; // 语句
        self.new_req_dialog = false; // 语句
    } // 块结束

    /// 新建请求对话框。
    pub(crate) fn show_new_request_dialog(&mut self, ctx: &egui::Context) { // 定义公开函数 show_new_request_dialog
        // 函数 show_new_request_dialog
        if !self.new_req_dialog { // 条件判断
            // 条件分支
            return; // 返回
        } // 块结束
        let mut create = false; // 变量 create
        let mut cancel = false; // 变量 cancel
        egui::Window::new("新建请求") // 调用 new
            .order(egui::Order::Foreground) // 语句
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0)) // 语句
            .collapsible(false) // 语句
            .resizable(false) // 语句
            .show(ctx, |ui| { // 调用方法 show
                // 语句
                ui.set_min_width(360.0); // 语句
                ui.add_space(4.0); // 语句
                ui.horizontal(|ui| { // 执行语句
                    // 语句
                    ui.label(RichText::new("名称").color(text_secondary()).size(12.0)); // 语句
                    ui.add( // 执行语句
                        // 语句
                        egui::TextEdit::singleline(&mut self.new_req_name) // 调用 singleline
                            .desired_width(250.0) // 语句
                            .hint_text("请求名称（可修改）"), // 语句
                    ); // 块结束
                }); // 语句
                ui.horizontal(|ui| { // 执行语句
                    // 语句
                    ui.label(RichText::new("方法").color(text_secondary()).size(12.0)); // 语句
                    egui::ComboBox::from_id_salt("new_req_method") // 调用 from_id_salt
                        .width(120.0) // 语句
                        .selected_text( // 调用方法 selected_text
                            // 语句
                            RichText::new(&self.new_req_method) // 调用 new
                                .color(method_color(&self.new_req_method)) // 语句
                                .strong(), // 语句
                        ) // 块结束
                        .show_ui(ui, |ui| { // 调用方法 show_ui
                            // 语句
                            for m in [ // 遍历循环
                                // 循环
                                "GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS", // 执行语句
                                "COPY", // 语句
                                "LINK", "UNLINK", "PURGE", "LOCK", "UNLOCK", "PROPFIND", // 执行语句
                                "VIEW",  // 语句
                                "TRACE", // 语句
                            ] { // 执行语句
                                // 语句
                                ui.selectable_value( // 执行语句
                                    // 语句
                                    &mut self.new_req_method, // 语句
                                    m.to_string(),            // 语句
                                    RichText::new(m).color(method_color(m)).strong(), // 字段 RichText
                                ); // 块结束
                            } // 块结束
                        }); // 语句
                    ui.label( // 执行语句
                        // 语句
                        RichText::new("POST/PUT/PATCH 自动带 Content-Type: application/json") // 调用 new
                            .color(text_secondary()) // 语句
                            .size(10.5), // 语句
                    ); // 块结束
                }); // 语句
                ui.add_space(10.0); // 语句
                ui.horizontal(|ui| { // 执行语句
                    // 语句
                    if ui // 条件分支
                        .add(egui::Button::new( // 调用方法 add
                            RichText::new("取消").color(text_secondary()), // 执行语句
                        )) // 语句
                        .clicked() // 调用方法 clicked
                    // 语句
                    { // 开始代码块
                        // 语句
                        cancel = true; // 语句
                    } // 块结束
                    if ui // 条件分支
                        .add( // 调用方法 add
                            // 语句
                            egui::Button::new(RichText::new("创建").color(Color32::WHITE).strong()) // 调用 new
                                .fill(brand()) // 语句
                                .rounding(Rounding::same(6.0)), // 语句
                        ) // 块结束
                        .clicked() // 调用方法 clicked
                    // 语句
                    { // 开始代码块
                        // 语句
                        create = true; // 语句
                    } // 块结束
                }); // 语句
            }); // 语句
        if create { // 条件判断
            // 条件分支
            self.create_request_from_dialog(); // 语句
        } else if cancel { // 否则若满足条件
            // 条件分支
            self.new_req_dialog = false; // 语句
        } // 块结束
    } // 块结束

    /// 「从 cURL 导入（粘贴）」弹窗：粘贴一条 curl 命令，点“解析为新标签”生成请求。
    pub(crate) fn show_curl_import_dialog(&mut self, ctx: &egui::Context) { // 定义公开函数 show_curl_import_dialog
        // 函数 show_curl_import_dialog
        if !self.curl_import_open { // 条件判断
            // 条件分支
            return; // 返回
        } // 块结束
        let mut parse = false; // 变量 parse
        let mut cancel = false; // 变量 cancel
        egui::Window::new("从 cURL 导入（粘贴）") // 调用 new
            .order(egui::Order::Foreground) // 语句
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0)) // 语句
            .collapsible(false) // 语句
            .resizable(true) // 语句
            .default_width(560.0) // 语句
            .show(ctx, |ui| { // 调用方法 show
                // 语句
                ui.set_min_width(520.0); // 语句
                ui.add_space(2.0); // 语句
                ui.label( // 语句
                    RichText::new("粘贴 curl 命令，例如：curl -X POST 'https://api.test/x' -H 'Content-Type: application/json' -d '{\"a\":1}'") // 调用 new
                        .color(text_secondary()) // 语句
                        .size(11.0), // 语句
                ); // 块结束
                ui.add_space(4.0); // 语句
                ui.add( // 执行语句
                    // 语句
                    egui::TextEdit::multiline(&mut self.curl_input) // 调用 multiline
                        .code_editor() // 语句
                        .desired_rows(6) // 语句
                        .desired_width(f32::INFINITY) // 语句
                        .hint_text("在此粘贴整条 curl 命令"), // 语句
                ); // 块结束
                ui.add_space(8.0); // 语句
                ui.horizontal(|ui| { // 执行语句
                    // 语句
                    if ui // 条件分支
                        .add( // 调用方法 add
                            // 语句
                            egui::Button::new(RichText::new("取消").color(text_secondary())) // 调用 new
                                .min_size(egui::vec2(84.0, 28.0)), // 语句
                        ) // 块结束
                        .clicked() // 调用方法 clicked
                    // 语句
                    { // 开始代码块
                        // 语句
                        cancel = true; // 语句
                    } // 块结束
                    if ui // 条件分支
                        .add( // 调用方法 add
                            // 语句
                            egui::Button::new( // 字段/参数 egui
                                // 调用 new
                                RichText::new("解析为新标签").color(Color32::WHITE).strong(), // 字段 RichText
                            ) // 块结束
                            .fill(brand()) // 语句
                            .rounding(Rounding::same(6.0)) // 语句
                            .min_size(egui::vec2(110.0, 28.0)), // 语句
                        ) // 块结束
                        .clicked() // 调用方法 clicked
                    // 语句
                    { // 开始代码块
                        // 语句
                        parse = true; // 语句
                    } // 块结束
                }); // 语句
            }); // 语句
        if parse { // 条件判断
            // 条件分支
            self.push_action(GuiAction::ImportCurlToTab); // 语句
            self.curl_import_open = false; // 语句
        } else if cancel { // 否则若满足条件
            // 条件分支
            self.curl_import_open = false; // 语句
        } // 块结束
    } // 块结束

    pub(crate) fn apply_pending_delete(&mut self, pd: PendingDelete) { // 定义公开函数 apply_pending_delete
        // 函数 apply_pending_delete
        match pd { // 模式匹配分支
            // 分支匹配
            PendingDelete::Collection { .. } => self.push_action(GuiAction::DeleteCollection), // 匹配分支
            PendingDelete::TreeItem { path, .. } => { // 匹配分支处理
                // 匹配分支
                if let Some(c) = self.tree.as_mut() { // 模式匹配条件分支
                    // 条件分支
                    remove_at(&mut c.item, &path); // 调用 remove_at
                } // 块结束
                self.push_action(GuiAction::SaveTree); // 语句
            } // 块结束
            PendingDelete::Tab { idx, .. } => { // 匹配分支处理
                // 匹配分支
                if self.tabs.len() > 1 && idx < self.tabs.len() { // 条件判断
                    // 条件分支
                    self.tabs.remove(idx); // 语句
                    if self.active >= self.tabs.len() { // 条件判断
                        // 条件分支
                        self.active = self.tabs.len() - 1; // 语句
                    } // 块结束
                } // 块结束
            } // 块结束
            PendingDelete::EnvVar { idx, .. } => { // 匹配分支处理
                // 匹配分支
                if idx < self.env_edit.len() { // 条件判断
                    // 条件分支
                    self.env_edit.remove(idx); // 语句
                } // 块结束
            } // 块结束
            PendingDelete::GlobalVar { idx, .. } => { // 匹配分支处理
                // 匹配分支
                if idx < self.globals_edit.len() { // 条件判断
                    // 条件分支
                    self.globals_edit.remove(idx); // 语句
                } // 块结束
            } // 块结束
        } // 块结束
    } // 块结束

    /// 删除/关闭确认弹窗（含半透明遮罩，拦截背景点击）。
    pub(crate) fn show_confirm_dialog(&mut self, ctx: &egui::Context) { // 定义公开函数 show_confirm_dialog
        // 函数 show_confirm_dialog
        let Some(pd) = self.pending_delete.clone() else { // 绑定变量 Some
            // 变量 Some
            return; // 返回
        }; // 块结束
        let mut confirm = false; // 变量 confirm
        let mut cancel = false; // 变量 cancel
        let screen = ctx.screen_rect(); // 变量 screen
        egui::Area::new(egui::Id::new("confirm_overlay")) // 调用 new
            .order(egui::Order::Middle) // 语句
            .fixed_pos(screen.min) // 语句
            .show(ctx, |ui| { // 调用方法 show
                // 语句
                let full = egui::Rect::from_min_size(screen.min, screen.size()); // 变量 full
                ui.painter() // 语句
                    .rect_filled(full, 0.0, egui::Color32::from_black_alpha(110)); // 语句
                let resp = ui.allocate_rect(full, egui::Sense::click()); // 变量 resp
                if resp.clicked() { // 条件判断
                    // 条件分支
                    cancel = true; // 语句
                } // 块结束
            }); // 语句
        egui::Window::new("确认操作") // 调用 new
            .order(egui::Order::Foreground) // 语句
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0)) // 语句
            .collapsible(false) // 语句
            .resizable(false) // 语句
            .show(ctx, |ui| { // 调用方法 show
                // 语句
                ui.set_min_width(320.0); // 语句
                ui.add_space(4.0); // 语句
                ui.label( // 执行语句
                    // 语句
                    RichText::new(pd.description()) // 调用 new
                        .color(text_primary()) // 语句
                        .size(12.5), // 语句
                ); // 块结束
                ui.add_space(10.0); // 语句
                ui.horizontal(|ui| { // 执行语句
                    // 语句
                    if ui // 条件分支
                        .add( // 调用方法 add
                            // 语句
                            egui::Button::new(RichText::new("取消").color(text_secondary())) // 调用 new
                                .min_size(egui::vec2(84.0, 28.0)), // 语句
                        ) // 块结束
                        .clicked() // 调用方法 clicked
                    // 语句
                    { // 开始代码块
                        // 语句
                        cancel = true; // 语句
                    } // 块结束
                    if ui // 条件分支
                        .add( // 调用方法 add
                            // 语句
                            egui::Button::new(RichText::new("确定").color(Color32::WHITE).strong()) // 调用 new
                                .fill(Color32::from_rgb(220, 38, 38)) // 语句
                                .rounding(Rounding::same(6.0)) // 语句
                                .min_size(egui::vec2(84.0, 28.0)), // 语句
                        ) // 块结束
                        .clicked() // 调用方法 clicked
                    // 语句
                    { // 开始代码块
                        // 语句
                        confirm = true; // 语句
                    } // 块结束
                }); // 语句
            }); // 语句
        if confirm { // 条件判断
            // 条件分支
            self.apply_pending_delete(pd); // 语句
            self.pending_delete = None; // 语句
        } else if cancel { // 否则若满足条件
            // 条件分支
            self.pending_delete = None; // 语句
        } // 块结束
    } // 块结束


    pub(crate) fn ui_topbar(&mut self, ctx: &egui::Context) { // 定义公开函数 ui_topbar
        // 函数 ui_topbar
        let ctx2 = ctx.clone(); // 变量 ctx2
        egui::TopBottomPanel::top("topbar") // 调用 top
            .frame( // 调用方法 frame
                // 语句
                egui::Frame::none() // 调用 none
                    .fill(bg_panel()) // 语句
                    .inner_margin(egui::Margin::symmetric(14.0, 10.0)), // 语句
            ) // 块结束
            .show(ctx, |ui| { // 调用方法 show
                // 语句
                top_accent(ui); // 调用 top_accent
                ui.horizontal(|ui| { // 执行语句
                    // 语句
                    let (rect, _) = // 调用 let
                        ui.allocate_exact_size(egui::vec2(30.0, 30.0), egui::Sense::hover()); // 语句
                    ui.painter() // 执行语句
                        .rect_filled(rect, Rounding::same(R_MD), brand()); // 语句
                    ui.painter().text( // 执行语句
                        // 语句
                        rect.center(),                    // 语句
                        egui::Align2::CENTER_CENTER,      // 字段 egui
                        "P",                              // 语句
                        egui::FontId::proportional(17.0), // 字段 egui
                        Color32::WHITE,                   // 字段 Color32
                    ); // 块结束
                    ui.add_space(8.0); // 语句
                    ui.vertical(|ui| { // 执行语句
                        // 语句
                        ui.label( // 执行语句
                            RichText::new("pmrs") // 执行语句
                                .strong() // 调用方法 strong
                                .size(17.0) // 调用方法 size
                                .color(text_primary()), // 调用方法 color
                        ); // 语句
                        ui.label( // 执行语句
                            // 语句
                            RichText::new("本地 API 客户端") // 调用 new
                                .color(text_secondary()) // 语句
                                .size(10.5), // 语句
                        ); // 块结束
                    }); // 语句
                    ui.add_space(14.0); // 语句
                    ui.separator(); // 语句
                    ui.add_space(6.0); // 语句
                    egui::Frame::none() // 调用 none
                        .fill(mix(bg_panel(), text_primary(), 0.05)) // 语句
                        .rounding(Rounding::same(R_MD)) // 语句
                        .inner_margin(egui::Margin::symmetric(10.0, 5.0)) // 语句
                        .show(ui, |ui| { // 调用方法 show
                            // 语句
                            ui.horizontal(|ui| { // 执行语句
                                // 语句
                                ui.label( // 执行语句
                                    // 语句
                                    RichText::new("搜索") // 调用 new
                                        .color(text_secondary()) // 语句
                                        .size(11.5), // 语句
                                ); // 块结束
                                ui.add( // 执行语句
                                    // 语句
                                    egui::TextEdit::singleline(&mut self.top_search) // 调用 singleline
                                        .frame(false) // 语句
                                        .hint_text("集合 / 请求…") // 语句
                                        .desired_width(250.0), // 语句
                                ); // 块结束
                            }); // 语句
                        }); // 语句
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { // 执行语句
                        // 语句
                        if ui // 条件分支
                            .add( // 调用方法 add
                                // 语句
                                egui::Button::new( // 字段/参数 egui
                                    RichText::new("保存").color(Color32::WHITE).strong(), // 执行语句
                                ) // 调用 new
                                .fill(brand()) // 语句
                                .rounding(Rounding::same(R_MD)) // 语句
                                .min_size(egui::vec2(64.0, 30.0)), // 语句
                            ) // 块结束
                            .clicked() // 调用方法 clicked
                        // 语句
                        { // 开始代码块
                            // 语句
                            self.push_action(GuiAction::SaveActive); // 语句
                        } // 块结束
                        ui.add_space(10.0); // 语句
                        let mut sel = self.theme; // 变量 sel
                        egui::ComboBox::from_id_salt("theme_sel") // 调用 from_id_salt
                            .width(120.0) // 语句
                            .selected_text( // 调用方法 selected_text
                                // 语句
                                RichText::new(THEMES[sel.min(THEMES.len() - 1)].name) // 调用 new
                                    .color(text_primary()) // 语句
                                    .size(12.0), // 语句
                            ) // 块结束
                            .show_ui(ui, |ui| { // 调用方法 show_ui
                                // 语句
                                for i in 0..THEMES.len() { // 遍历循环
                                    // 循环
                                    ui.selectable_value(&mut sel, i, THEMES[i].name); // 执行语句
                                    // 语句
                                } // 块结束
                            }); // 语句
                        if sel != self.theme { // 条件判断
                            // 条件分支
                            self.theme = sel; // 语句
                            self.follow_system = false; // 语句
                            FOLLOW_SYSTEM.store(false, Ordering::Relaxed); // 语句
                            apply_theme(&ctx2, sel); // 调用 apply_theme
                            self.push_action(GuiAction::SaveTheme(sel)); // 调用 save_theme
                        } // 块结束
                        ui.label(RichText::new("主题").color(text_secondary()).size(11.5)); // 语句
                        ui.add_space(10.0); // 语句
                        let cur = self // 变量 cur
                            .env_files // 语句
                            .get(self.env_sel) // 语句
                            .map(file_name) // 语句
                            .unwrap_or_else(|| "无环境".into()); // 语句
                        egui::ComboBox::from_id_salt("env_top") // 调用 from_id_salt
                            .width(140.0) // 语句
                            .selected_text(RichText::new(cur).color(text_primary()).size(12.0)) // 语句
                            .show_ui(ui, |ui| { // 调用方法 show_ui
                                // 语句
                                for i in 0..self.env_files.len() { // 遍历循环
                                    // 循环
                                    ui.selectable_value( // 执行语句
                                        &mut self.env_sel, // 执行语句
                                        i, // 传入或列举 i
                                        file_name(&self.env_files[i]), // 调用 file_name
                                    ); // 语句
                                } // 块结束
                            }); // 语句
                        ui.label(RichText::new("环境").color(text_secondary()).size(11.5)); // 语句
                        ui.add_space(10.0); // 语句
                        ui.add( // 执行语句
                            egui::DragValue::new(&mut self.timeout) // 字段/参数 egui
                                .range(1..=600) // 调用方法 range
                                .suffix("s"), // 调用方法 suffix
                        ); // 语句
                        ui.label(RichText::new("超时").color(text_secondary()).size(11.5)); // 语句
                        ui.add_space(8.0); // 语句
                        if ui // 条件分支
                            .add( // 调用方法 add
                                // 语句
                                egui::Button::new( // 字段/参数 egui
                                    RichText::new("刷新").color(text_secondary()).size(12.0), // 执行语句
                                ) // 调用 new
                                .frame(false), // 语句
                            ) // 块结束
                            .clicked() // 调用方法 clicked
                        // 语句
                        { // 开始代码块
                            // 语句
                            self.push_action(GuiAction::RefreshAll); // 语句
                        } // 块结束
                    }); // 语句
                }); // 语句
                let r = ui.max_rect(); // 变量 r
                ui.painter() // 语句
                    .hline( // 调用方法 hline
                        r.left()..=r.right(), // 执行语句
                        r.bottom(), // 执行语句
                        Stroke::new(1.0_f32, border()), // 执行语句
                    ); // 语句
            }); // 语句
    } // 块结束
      // ---- 左侧栏 -----------------------------------------------------------

    pub(crate) fn ui_main(&mut self, ctx: &egui::Context) { // 定义公开函数 ui_main
        // 函数 ui_main
        egui::CentralPanel::default() // 调用 default
            .frame( // 调用方法 frame
                // 语句
                egui::Frame::none() // 调用 none
                    .fill(app_top()) // 语句
                    .inner_margin(egui::Margin::symmetric(16.0, 12.0)), // 语句
            ) // 块结束
            .show(ctx, |ui| { // 调用方法 show
                // 语句
                paint_app_gradient(ui); // 调用 paint_app_gradient
                self.ui_request_tabs(ui); // 语句
                ui.add_space(8.0); // 语句
                let mut send = false; // 变量 send
                card(true) // 调用 card
                    .show(ui, |ui| { // 调用方法 show
                        // 语句
                        send = self.ui_request_card(ui); // 语句
                    }); // 语句
                ui.add_space(12.0); // 语句
                card(true) // 调用 card
                    .show(ui, |ui| { // 调用方法 show
                        // 语句
                        self.ui_response(ui); // 语句
                    }); // 语句
                ui.add_space(10.0); // 语句
                ui.horizontal(|ui| { // 执行语句
                    // 语句
                    if !self.message.is_empty() { // 条件判断
                        // 条件分支
                        let (r, _) = // 调用 let
                            ui.allocate_exact_size(egui::vec2(7.0, 7.0), egui::Sense::hover()); // 语句
                        ui.painter().circle_filled(r.center(), 3.0, brand()); // 语句
                        ui.add_space(4.0); // 语句
                        ui.label( // 执行语句
                            RichText::new(&self.message) // 执行语句
                                .color(text_secondary()) // 调用方法 color
                                .size(12.0), // 调用方法 size
                        ); // 语句
                    } // 块结束
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { // 执行语句
                        // 语句
                        if ui // 条件分支
                            .add( // 调用方法 add
                                // 语句
                                egui::Button::new( // 字段/参数 egui
                                    // 调用 new
                                    RichText::new("导出集合").color(Color32::WHITE).strong(), // 字段 RichText
                                ) // 块结束
                                .fill(brand()) // 语句
                                .rounding(Rounding::same(R_MD)), // 语句
                            ) // 块结束
                            .clicked() // 调用方法 clicked
                        // 语句
                        { // 开始代码块
                            // 语句
                            self.push_action(GuiAction::ExportSelected); // 语句
                        } // 块结束
                        egui::Frame::none() // 调用 none
                            .fill(mix(bg_app(), text_primary(), 0.05)) // 语句
                            .rounding(Rounding::same(R_MD)) // 语句
                            .inner_margin(egui::Margin::symmetric(10.0, 5.0)) // 语句
                            .show(ui, |ui| { // 调用方法 show
                                // 语句
                                ui.add( // 执行语句
                                    // 语句
                                    egui::TextEdit::singleline(&mut self.export_path) // 调用 singleline
                                        .frame(false) // 语句
                                        .hint_text("导出路径（留空=默认 exports/）") // 语句
                                        .desired_width(240.0), // 语句
                                ); // 块结束
                            }); // 语句
                    }); // 语句
                }); // 语句
                if send { // 条件判断
                    // 条件分支
                    self.push_action(GuiAction::SendActive { tab_idx: self.active }); // 语句
                } // 块结束
            }); // 语句
    } // 块结束
    pub(crate) fn ui_request_tabs(&mut self, ui: &mut egui::Ui) { // 定义公开函数 ui_request_tabs
        // 函数 ui_request_tabs
        let mut select: Option<usize> = None; // 变量 select
        let mut close: Option<usize> = None; // 变量 close
        let mut add = false; // 变量 add
        let mut start_rename: Option<(usize, String)> = None; // 变量 start_rename
        let mut commit_rename: Option<(usize, String)> = None; // 变量 commit_rename
        let mut cancel_rename = false; // 变量 cancel_rename
        ui.horizontal_wrapped(|ui| { // 执行语句
            // 语句
            for i in 0..self.tabs.len() { // 遍历循环
                // 循环
                let title = self.tabs[i].title.clone(); // 变量 title
                let active = self.active == i; // 变量 active
                let bg = if active { // 绑定变量 bg
                    bg_panel() // 调用 bg_panel
                } else { // 否则分支
                    Color32::TRANSPARENT // 执行语句
                }; // 变量 bg
                let border_c = if active { // 绑定变量 border_c
                    brand() // 调用 brand
                } else { // 否则分支
                    Color32::TRANSPARENT // 执行语句
                }; // 变量 border_c
                let tc = if active { brand() } else { text_secondary() }; // 变量 tc
                let renaming = self.renaming_tab == Some(i); // 变量 renaming
                egui::Frame::none() // 调用 none
                    .fill(bg) // 语句
                    .stroke(Stroke::new(1.0_f32, border_c)) // 语句
                    .rounding(Rounding::same(R_MD)) // 语句
                    .inner_margin(egui::Margin::symmetric(10.0, 5.0)) // 语句
                    .show(ui, |ui| { // 调用方法 show
                        // 语句
                        ui.horizontal(|ui| { // 执行语句
                            // 语句
                            if renaming { // 条件判断
                                // 条件分支
                                let resp = ui.add( // 变量 resp
                                    egui::TextEdit::singleline(&mut self.rename_tab_text) // 调用 singleline
                                        .desired_width(130.0) // 语句
                                        .font(egui::TextStyle::Body), // 语句
                                ); // 块结束
                                if self.rename_tab_focus { // 条件判断
                                    // 条件分支
                                    resp.request_focus(); // 语句
                                    self.rename_tab_focus = false; // 语句
                                } // 块结束
                                let enter = ui.input(|x| x.key_pressed(egui::Key::Enter)); // 变量 enter
                                let esc = ui.input(|x| x.key_pressed(egui::Key::Escape)); // 变量 esc
                                if enter || resp.lost_focus() { // 条件判断
                                    // 条件分支
                                    commit_rename = Some((i, self.rename_tab_text.clone())); // 赋值 commit_rename
                                    // 语句
                                } // 块结束
                                if esc { // 条件判断
                                    // 条件分支
                                    cancel_rename = true; // 语句
                                } // 块结束
                            } else { // 否则分支
                                // 语句
                                let resp = ui.add( // 绑定变量 resp
                                    // 变量 resp
                                    egui::Button::new( // 字段/参数 egui
                                        // 调用 new
                                        RichText::new(&title).color(tc).size(12.5).strong(), // 字段 RichText
                                    ) // 块结束
                                    .frame(false), // 语句
                                ); // 块结束
                                if resp.double_clicked() { // 条件判断
                                    // 条件分支
                                    select = Some(i); // 语句
                                    start_rename = Some((i, title.clone())); // 语句
                                } else if resp.clicked() { // 否则若满足条件
                                    // 条件分支
                                    if active { // 条件判断
                                        // 条件分支
                                        // 点击当前标签标题 → 进入重命名
                                        start_rename = Some((i, title.clone())); // 赋值 start_rename
                                    // 语句
                                    } else { // 否则分支
                                        // 语句
                                        select = Some(i); // 语句
                                    } // 块结束
                                } // 块结束
                            } // 块结束
                            if ui // 条件分支
                                .add( // 调用方法 add
                                    // 语句
                                    egui::Button::new( // 字段/参数 egui
                                        // 调用 new
                                        RichText::new("×") // 调用 new
                                            .color(if active { brand() } else { text_secondary() }) // 语句
                                            .size(13.0), // 语句
                                    ) // 块结束
                                    .frame(false), // 语句
                                ) // 块结束
                                .clicked() // 调用方法 clicked
                            // 语句
                            { // 开始代码块
                                // 语句
                                close = Some(i); // 语句
                            } // 块结束
                        }); // 语句
                    }); // 语句
            } // 块结束
            if ui // 条件分支
                .add( // 调用方法 add
                    // 语句
                    egui::Button::new(RichText::new("＋ 新建标签").color(brand())) // 调用 new
                        .fill(brand_soft()) // 语句
                        .rounding(Rounding::same(R_MD)), // 语句
                ) // 块结束
                .clicked() // 调用方法 clicked
            // 语句
            { // 开始代码块
                // 语句
                add = true; // 语句
            } // 块结束
        }); // 语句
        if let Some(i) = select { // 模式匹配条件分支
            // 条件分支
            self.active = i; // 语句
        } // 块结束
        if let Some((i, t)) = start_rename { // 模式匹配条件分支
            // 条件分支
            self.renaming_tab = Some(i); // 语句
            self.rename_tab_text = t; // 语句
            self.rename_tab_focus = true; // 语句
        } // 块结束
        if let Some((i, t)) = commit_rename { // 模式匹配条件分支
            // 条件分支
            let t = t.trim().to_string(); // 变量 t
            if !t.is_empty() && i < self.tabs.len() { // 条件判断
                // 条件分支
                self.tabs[i].title = t; // 语句
            } // 块结束
            self.renaming_tab = None; // 语句
        } // 块结束
        if cancel_rename { // 条件判断
            // 条件分支
            self.renaming_tab = None; // 语句
        } // 块结束
        if let Some(i) = close { // 模式匹配条件分支
            // 条件分支
            if self.tabs.len() > 1 { // 条件判断
                // 条件分支
                self.pending_delete = Some(PendingDelete::Tab { // 赋值 self.pending_delete
                    // 语句
                    idx: i,                            // 字段 idx
                    title: self.tabs[i].title.clone(), // 字段 title
                }); // 语句
            } // 块结束
            if self.renaming_tab == Some(i) { // 条件判断
                // 条件分支
                self.renaming_tab = None; // 语句
            } // 块结束
        } // 块结束
        if add { // 条件判断
            // 条件分支
            self.open_new_request_dialog(); // 语句
        } // 块结束
    } // 块结束

} // 结束代码块

pub fn flatten(items: &[Item], prefix: &str, out: &mut Vec<(String, Request, Option<String>)>) { // 定义公开函数 flatten
    // 函数 flatten
    for it in items { // 遍历循环
        // 循环
        let name = if prefix.is_empty() { // 绑定变量 name
            // 变量 name
            it.name.clone() // 语句
        } else { // 否则分支
            // 语句
            format!("{} / {}", prefix, it.name) // 语句
        }; // 块结束
        if let Some(children) = &it.item { // 模式匹配条件分支
            // 条件分支
            flatten(children, &name, out); // 调用 flatten
        } // 块结束
        if let Some(req) = &it.request { // 模式匹配条件分支
            // 条件分支
            let desc = it.description.as_ref().map(|d| match d { // 绑定变量 desc
                // 变量 desc
                serde_json::Value::String(s) => s.clone(), // 匹配分支
                other => other.to_string(),                // 匹配分支
            }); // 语句
            out.push((name, req.clone(), desc)); // 语句
        } // 块结束
    } // 块结束
} // 块结束

/// 集合树的一行（用于 GUI 树形展示与 CRUD）
pub(crate) struct TreeRow { // 定义结构体 TreeRow
    // 结构体 TreeRow
    pub(crate) path: Vec<usize>,       // 字段 path
    pub(crate) depth: usize,           // 字段 depth
    pub(crate) is_folder: bool,        // 字段 is_folder
    pub(crate) name: String,           // 字段 name
    pub(crate) method: Option<String>, // 字段 method
} // 块结束

pub(crate) fn collect_rows(items: &[Item], depth: usize, prefix: &mut Vec<usize>, out: &mut Vec<TreeRow>) { // 定义公开函数 collect_rows
    // 函数 collect_rows
    for (i, it) in items.iter().enumerate() { // 遍历循环
        // 循环
        prefix.push(i); // 语句
        let is_folder = it.request.is_none() && it.item.is_some(); // 变量 is_folder
        out.push(TreeRow { // 执行语句
            // 语句
            path: prefix.clone(),                                  // 字段 path
            depth,                                                 // 语句
            is_folder,                                             // 语句
            name: it.name.clone(),                                 // 字段 name
            method: it.request.as_ref().map(|r| r.method.clone()), // 字段 method
        }); // 语句
        if let Some(children) = &it.item { // 模式匹配条件分支
            // 条件分支
            collect_rows(children, depth + 1, prefix, out); // 调用 collect_rows
        } // 块结束
        prefix.pop(); // 语句
    } // 块结束
} // 块结束

pub(crate) fn item_at_mut<'a>(items: &'a mut Vec<Item>, path: &[usize]) -> Option<&'a mut Item> { // 定义公开函数 item_at_mut
    // 函数 item_at_mut
    if path.is_empty() { // 条件判断
        // 条件分支
        return None; // 返回
    } // 块结束
    if path.len() == 1 { // 条件判断
        // 条件分支
        return items.get_mut(path[0]); // 返回
    } // 块结束
    let head = items.get_mut(path[0])?; // 变量 head
    let children = head.item.as_mut()?; // 变量 children
    item_at_mut(children, &path[1..]) // 调用 item_at_mut
} // 块结束

pub(crate) fn item_at<'a>(items: &'a [Item], path: &[usize]) -> Option<&'a Item> { // 定义公开函数 item_at
    // 函数 item_at
    if path.is_empty() { // 条件判断
        // 条件分支
        return None; // 返回
    } // 块结束
    if path.len() == 1 { // 条件判断
        // 条件分支
        return items.get(path[0]); // 返回
    } // 块结束
    let head = items.get(path[0])?; // 变量 head
    item_at(head.item.as_ref()?, &path[1..]) // 调用 item_at
} // 块结束

pub(crate) fn remove_at(items: &mut Vec<Item>, path: &[usize]) -> Option<Item> { // 定义公开函数 remove_at
    // 函数 remove_at
    if path.is_empty() { // 条件判断
        // 条件分支
        return None; // 返回
    } // 块结束
    if path.len() == 1 { // 条件判断
        // 条件分支
        if path[0] < items.len() { // 条件判断
            // 条件分支
            return Some(items.remove(path[0])); // 返回
        } // 块结束
        return None; // 返回
    } // 块结束
    let head = items.get_mut(path[0])?; // 变量 head
    remove_at(head.item.as_mut()?, &path[1..]) // 调用 remove_at
} // 块结束

pub(crate) fn short_title(name: &str) -> String { // 定义公开函数 short_title
    // 函数 short_title
    name.rsplit('/').next().unwrap_or(name).trim().to_string() // 语句
} // 块结束

/// 沿集合项路径收集继承自集合/文件夹的 auth、变量与事件（后者含 pre-request/test）。
pub fn collect_inherited( // 定义公开函数 collect_inherited
    coll: &Collection, // 字段/参数 coll
    path: &[usize], // 字段/参数 path
) -> (Option<Auth>, HashMap<String, String>, Vec<Event>) { // 执行语句
    // 函数 collect_inherited
    let mut auth = coll.auth.clone(); // 变量 auth
    let mut vars: HashMap<String, String> = HashMap::new(); // 变量 vars
    let mut events: Vec<Event> = coll.event.clone(); // 变量 events
    let mut items: &[Item] = &coll.item; // 变量 items
    for &idx in path { // 遍历循环
        // 循环
        match items.get(idx) { // 模式匹配分支
            // 分支匹配
            Some(it) => { // 构造有值选项
                // 匹配分支
                if let Some(a) = &it.auth { // 模式匹配条件分支
                    // 条件分支
                    auth = Some(a.clone()); // 语句
                } // 块结束
                for v in &it.variable { // 遍历循环
                    // 循环
                    if v.enabled.unwrap_or(true) { // 条件判断
                        // 条件分支
                        vars.insert(v.key.clone(), value_str(&v.value)); // 语句
                    } // 块结束
                } // 块结束
                events.extend(it.event.iter().cloned()); // 语句
                items = it.item.as_deref().unwrap_or(&[]); // 语句
            } // 块结束
            None => break, // 匹配分支
        } // 块结束
    } // 块结束
    (auth, vars, events) // 语句
} // 块结束
pub fn value_str(v: &serde_json::Value) -> String { // 定义公开函数 value_str
    // 函数 value_str
    match v { // 模式匹配分支
        // 分支匹配
        serde_json::Value::String(s) => s.clone(), // 匹配分支
        serde_json::Value::Null => String::new(),  // 匹配分支
        other => other.to_string(),                // 匹配分支
    } // 块结束
} // 块结束

/// 请求体类型（内部键）→ 中文标签
pub(crate) fn body_type_label(t: &str) -> &'static str { // 定义公开函数 body_type_label
    // 函数 body_type_label
    match t { // 模式匹配分支
        // 分支匹配
        "form-data" => "form-data 表单", // 匹配分支
        "x-www-form-urlencoded" => "x-www-form-urlencoded 表单", // 匹配分支
        "raw" => "raw 原始",             // 匹配分支
        "binary" => "binary 二进制",     // 匹配分支
        "graphql" => "GraphQL 查询",     // 匹配分支
        "none" => "无",                  // 匹配分支
        _ => "无",                       // 匹配分支
    } // 块结束
} // 块结束

/// 导入格式（内部键）→ 中文标签
pub(crate) fn import_format_label(f: &str) -> &'static str { // 定义公开函数 import_format_label
    // 函数 import_format_label
    match f { // 模式匹配分支
        // 分支匹配
        "postman" => "Postman 集合",      // 匹配分支
        "openapi" => "OpenAPI / Swagger", // 匹配分支
        "curl" => "cURL 命令",            // 匹配分支
        "har" => "HAR 抓包",              // 匹配分支
        _ => "Postman 集合",              // 匹配分支
    } // 块结束
} // 块结束

pub(crate) fn grant_label(g: &str) -> &'static str { // 定义公开函数 grant_label
    // 函数 grant_label
    match g { // 模式匹配分支
        // 分支匹配
        "password" => "密码模式 (password)", // 匹配分支
        "refresh_token" => "刷新令牌 (refresh_token)", // 匹配分支
        _ => "客户端凭证 (client_credentials)", // 匹配分支
    } // 块结束
} // 块结束

pub(crate) fn default_auth_keys(kind: &str) -> &'static [&'static str] { // 定义公开函数 default_auth_keys
    // 函数 default_auth_keys
    match kind { // 模式匹配分支
        // 分支匹配
        "oauth1" => &["consumerKey", "consumerSecret", "token", "tokenSecret"], // 匹配分支
        "awsv4" => &[ // 匹配分支处理
            "accessKey", // 执行语句
            "secretKey", // 执行语句
            "region", // 执行语句
            "service", // 执行语句
            "sessionToken", // 执行语句
        ], // 匹配分支
        "jwt" => &["algorithm", "secret", "payload", "token"],                  // 匹配分支
        "digest" => &["username", "password"],                                  // 匹配分支
        "ntlm" => &["username", "password"],                                    // 匹配分支
        _ => &[],                                                               // 匹配分支
    } // 块结束
} // 块结束

pub(crate) fn example_to_record(ex: &ResponseExample) -> ResponseRecord { // 定义公开函数 example_to_record
    // 函数 example_to_record
    ResponseRecord { // 构造或分支 ResponseRecord
        // 语句
        status: ex.status.clone().unwrap_or_default(), // 字段 status
        code: ex.code.unwrap_or(0),                    // 字段 code
        headers: ex // 语句
            .header // 语句
            .iter() // 语句
            .map(|h| (h.key.clone(), h.value.clone())) // 语句
            .collect(), // 语句
        body: ex.body.clone().unwrap_or_default(),     // 字段 body
        binary: false,                                 // 字段 binary
        body_truncated: false,                         // 字段 body_truncated
        elapsed_ms: 0,                                 // 字段 elapsed_ms
        final_url: String::new(),                      // 字段 final_url
        dns_ms: None,                                  // 字段 dns_ms
        tcp_ms: None,                                  // 字段 tcp_ms
        ttfb_ms: None,                                 // 字段 ttfb_ms
        download_ms: None,                             // 字段 download_ms
    } // 块结束
} // 块结束

pub(crate) fn oauth2_field( // 定义公开函数 oauth2_field
    // 函数 oauth2_field
    ui: &mut egui::Ui,                 // 字段 ui
    map: &mut HashMap<String, String>, // 字段 map
    label: &str,                       // 字段 label
    key: &str,                         // 字段 key
    secret: bool,                      // 字段 secret
) { // 执行语句
    // 语句
    ui.horizontal(|ui| { // 执行语句
        // 语句
        ui.add_sized( // 执行语句
            // 语句
            [150.0, 20.0], // 语句
            egui::Label::new(RichText::new(label).color(text_secondary()).size(12.0)), // 字段 egui
        ); // 块结束
        let mut val = map.get(key).cloned().unwrap_or_default(); // 变量 val
        if ui // 条件分支
            .add( // 调用方法 add
                // 语句
                egui::TextEdit::singleline(&mut val) // 调用 singleline
                    .password(secret) // 语句
                    .desired_width(300.0), // 语句
            ) // 块结束
            .changed() // 调用方法 changed
        // 语句
        { // 开始代码块
            // 语句
            map.insert(key.to_string(), val); // 语句
        } // 块结束
    }); // 语句
} // 块结束

/// raw 子语言标签 → Postman 存储用小写键
pub(crate) fn raw_lang_key(l: &str) -> &'static str { // 定义公开函数 raw_lang_key
    // 函数 raw_lang_key
    match l { // 模式匹配分支
        // 分支匹配
        "JSON" => "json",             // 匹配分支
        "XML" => "xml",               // 匹配分支
        "HTML" => "html",             // 匹配分支
        "JavaScript" => "javascript", // 匹配分支
        _ => "text",                  // 匹配分支
    } // 块结束
} // 块结束

/// Postman 存储用小写语言键 → 标签
pub fn raw_lang_label(l: &str) -> &'static str { // 定义公开函数 raw_lang_label
    // 函数 raw_lang_label
    match l.to_ascii_lowercase().as_str() { // 模式匹配分支
        // 分支匹配
        "json" => "JSON",             // 匹配分支
        "xml" => "XML",               // 匹配分支
        "html" => "HTML",             // 匹配分支
        "javascript" => "JavaScript", // 匹配分支
        _ => "Text",                  // 匹配分支
    } // 块结束
} // 块结束

pub fn file_name(p: &PathBuf) -> String { // 定义公开函数 file_name
    // 函数 file_name
    p.file_stem() // 语句
        .map(|s| s.to_string_lossy().to_string()) // 语句
        .unwrap_or_else(|| p.display().to_string()) // 语句
} // 块结束

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    // 模块 tests
    use super::*; // 引入依赖

    #[test] // 语句
    fn body_types_build_correctly() { // 定义函数 body_types_build_correctly
        // 函数 body_types_build_correctly
        let mut t = Tab::new(1); // 变量 t

        // 无请求体
        t.body_type = "none".into(); // 语句
        assert!(t.build_request().body.is_none()); // 语句

        // raw / JSON（中文说明）
        t.body_type = "raw".into(); // 语句
        t.raw_lang = "JSON".into(); // 语句
        t.body = "{\"a\":1}".into(); // 语句
        let b = t.build_request().body.unwrap(); // 变量 b
        assert_eq!(b.mode, "raw"); // 语句
        assert_eq!(b.raw.as_deref(), Some("{\"a\":1}")); // 语句
        assert_eq!(b.raw_content_type().as_deref(), Some("application/json")); // 语句

        // x-www-form-urlencoded（中文说明：地址）
        t.body_type = "x-www-form-urlencoded".into(); // 语句
        t.url_rows = vec![KVRow { // 赋值 t.url_rows
            // 语句
            key: "a".into(),   // 字段 key
            value: "1".into(), // 字段 value
            disabled: false,   // 字段 disabled
            is_file: false,    // 字段 is_file
        }]; // 语句
        let b = t.build_request().body.unwrap(); // 变量 b
        assert_eq!(b.mode, "urlencoded"); // 语句
        assert_eq!(b.urlencoded[0].key, "a"); // 语句
        assert_eq!(b.urlencoded[0].value, "1"); // 语句

        // form-data（含文件行）
        t.body_type = "form-data".into(); // 语句
        t.form_rows = vec![KVRow { // 赋值 t.form_rows
            // 语句
            key: "f".into(),          // 字段 key
            value: "C:/x.bin".into(), // 字段 value
            disabled: false,          // 字段 disabled
            is_file: true,            // 字段 is_file
        }]; // 语句
        let b = t.build_request().body.unwrap(); // 变量 b
        assert_eq!(b.mode, "formdata"); // 语句
        assert_eq!(b.formdata[0].typ.as_deref(), Some("file")); // 语句
        assert_eq!( // 断言校验结果
            // 语句
            b.formdata[0].src.as_ref().and_then(|v| v.as_str()), // 语句
            Some("C:/x.bin")                                     // 调用 Some
        ); // 块结束

        // binary（本地文件）
        t.body_type = "binary".into(); // 语句
        t.file_path = "C:/x.bin".into(); // 语句
        let b = t.build_request().body.unwrap(); // 变量 b
        assert_eq!(b.mode, "file"); // 语句
        assert_eq!(b.file.unwrap().src.as_deref(), Some("C:/x.bin")); // 语句

        // GraphQL（中文说明）
        t.body_type = "graphql".into(); // 语句
        t.gql_query = "query{a}".into(); // 语句
        t.gql_vars = "{}".into(); // 语句
        let b = t.build_request().body.unwrap(); // 变量 b
        assert_eq!(b.mode, "graphql"); // 语句
        assert_eq!(b.graphql.unwrap().query, "query{a}"); // 语句
    } // 块结束

    #[test] // 语句
    fn label_mappings() { // 定义函数 label_mappings
        // 函数 label_mappings
        assert_eq!(raw_lang_key("JSON"), "json"); // 语句
        assert_eq!(raw_lang_key("JavaScript"), "javascript"); // 语句
        assert_eq!(raw_lang_label("xml"), "XML"); // 语句
        assert_eq!(body_type_label("form-data"), "form-data 表单"); // 语句
        assert_eq!(import_format_label("openapi"), "OpenAPI / Swagger"); // 语句
    } // 块结束
} // 块结束
