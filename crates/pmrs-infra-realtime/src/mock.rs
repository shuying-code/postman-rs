//! Local mock server: replays saved example responses from a collection.（中文说明：服务端、响应）
use pmrs_domain::model::{Collection, Item}; // 引入依赖
use anyhow::{Context, Result}; // 引入依赖
use std::collections::HashMap; // 引入依赖
use std::io::{BufRead, BufReader, Read, Write}; // 引入依赖
use std::net::{TcpListener, TcpStream}; // 引入依赖
use std::sync::atomic::{AtomicUsize, Ordering}; // 引入依赖
use std::sync::Arc; // 引入依赖
use std::time::Duration; // 引入依赖

const MAX_REQUEST_LINE: usize = 16 * 1024; // 变量 MAX_REQUEST_LINE
const MAX_CONNECTIONS: usize = 64; // 变量 MAX_CONNECTIONS
const IO_TIMEOUT_SECS: u64 = 10; // 变量 IO_TIMEOUT_SECS

type Route = (u16, Vec<(String, String)>, String); // 语句
fn url_path(raw: &str) -> String { // 定义函数 url_path
    // 函数 url_path
    if let Ok(u) = url::Url::parse(raw) { // 模式匹配条件分支
        // 条件分支
        return u.path().to_string(); // 返回
    } // 块结束
    let rest = raw.splitn(2, "://").nth(1).unwrap_or(raw); // 变量 rest
    let after_host = rest // 绑定变量 after_host
        .split_once('/') // 调用方法 split_once
        .map(|(_, p)| format!("/{}", p)) // 映射转换值
        .unwrap_or("/".into()); // 变量 after_host
    after_host.split('?').next().unwrap_or("/").to_string() // 语句
} // 块结束
fn walk(items: &[Item], routes: &mut HashMap<String, Arc<Route>>) { // 定义函数 walk
    // 函数 walk
    for it in items { // 遍历循环
        // 循环
        if let Some(req) = &it.request { // 模式匹配条件分支
            // 条件分支
            if let Some(ex) = it.response.first() { // 模式匹配条件分支
                // 条件分支
                let code = ex.code.unwrap_or(200); // 变量 code
                let mut headers = Vec::new(); // 变量 headers
                for h in &ex.header { // 遍历循环
                    // 循环
                    headers.push((h.key.clone(), h.value.clone())); // 语句
                } // 块结束
                let body = ex.body.clone().unwrap_or_default(); // 变量 body
                let key = format!("{} {}", req.method.to_uppercase(), url_path(&req.url.raw)); // 变量 key
                routes.insert(key, Arc::new((code, headers, body))); // 语句
            } // 块结束
        } // 块结束
        if let Some(children) = &it.item { // 模式匹配条件分支
            // 条件分支
            walk(children, routes); // 调用 walk
        } // 块结束
    } // 块结束
} // 块结束
fn reason(code: u16) -> &'static str { // 定义函数 reason
    // 函数 reason
    match code { // 模式匹配分支
        // 分支匹配
        200 => "OK",                    // 匹配分支
        201 => "Created",               // 匹配分支
        202 => "Accepted",              // 匹配分支
        204 => "No Content",            // 匹配分支
        301 => "Moved Permanently",     // 匹配分支
        302 => "Found",                 // 匹配分支
        400 => "Bad Request",           // 匹配分支
        401 => "Unauthorized",          // 匹配分支
        403 => "Forbidden",             // 匹配分支
        404 => "Not Found",             // 匹配分支
        500 => "Internal Server Error", // 匹配分支
        _ => "OK",                      // 匹配分支
    } // 块结束
} // 块结束
struct ConnectionGuard(Arc<AtomicUsize>); // 语句

impl Drop for ConnectionGuard { // 实现方法或特征
    // 实现
    fn drop(&mut self) { // 定义函数 drop
        // 函数 drop
        self.0.fetch_sub(1, Ordering::AcqRel); // 语句
    } // 块结束
} // 块结束

fn valid_header_name(name: &str) -> bool { // 定义函数 valid_header_name
    // 函数 valid_header_name
    !name.is_empty() // 执行语句
        && name.len() <= 256 // 执行语句
        && name.bytes().all(|b| { // 执行语句
            // 语句
            b.is_ascii_alphanumeric() // 语句
            || matches!( // 语句
                b, // 语句
                b'!' | b'#' | b'$' | b'%' | b'&' | b'\'' | b'*' | b'+' | b'-' | b'.' | b'^' | b'_' | b'`' | b'|' | b'~' // 语句
            ) // 语句
        }) // 语句
} // 块结束

fn valid_header_value(value: &str) -> bool { // 定义函数 valid_header_value
    // 函数 valid_header_value
    value.len() <= 8192 && !value.chars().any(|c| c.is_control()) // 语句
} // 块结束

fn hop_by_hop_header(name: &str) -> bool { // 定义函数 hop_by_hop_header
    // 函数 hop_by_hop_header
    matches!( // 执行语句
        // 语句
        name.to_ascii_lowercase().as_str(), // 语句
        "connection" // 匹配分支
            | "content-length" // 匹配分支
            | "keep-alive" // 匹配分支
            | "proxy-authenticate" // 匹配分支
            | "proxy-authorization" // 匹配分支
            | "te" // 匹配分支
            | "trailer" // 匹配分支
            | "transfer-encoding" // 匹配分支
            | "upgrade"  // 匹配分支
    ) // 语句
} // 块结束

fn write_response( // 定义函数 write_response
    // 函数 write_response
    stream: &mut TcpStream,       // 字段 stream
    code: u16,                    // 字段 code
    headers: &[(String, String)], // 字段 headers
    body: &str,                   // 字段 body
) { // 执行语句
    // 语句
    let code = if (100..=599).contains(&code) { // 绑定变量 code
        code // 执行语句
    } else { // 否则分支
        500 // 执行语句
    }; // 变量 code
    let mut resp = format!("HTTP/1.1 {} {}\r\n", code, reason(code)); // 变量 resp
    let mut has_ct = false; // 变量 has_ct
    for (k, v) in headers { // 遍历循环
        // 循环
        if !valid_header_name(k) || !valid_header_value(v) || hop_by_hop_header(k) { // 条件判断
            // 条件分支
            continue; // 语句
        } // 块结束
        if k.eq_ignore_ascii_case("content-type") { // 条件判断
            // 条件分支
            has_ct = true; // 语句
        } // 块结束
        resp.push_str(&format!("{}: {}\r\n", k, v)); // 语句
    } // 块结束
    if !has_ct { // 条件判断
        // 条件分支
        resp.push_str("Content-Type: application/json\r\n"); // 语句
    } // 块结束
    resp.push_str(&format!("Content-Length: {}\r\n", body.len())); // 语句
    resp.push_str("Connection: close\r\n\r\n"); // 语句
    resp.push_str(body); // 语句
    let _ = stream.write_all(resp.as_bytes()); // 变量 _
    let _ = stream.flush(); // 变量 _
} // 块结束

fn handle(mut stream: TcpStream, routes: Arc<HashMap<String, Arc<Route>>>, delay_ms: u64) { // 定义函数 handle
    // 函数 handle
    let timeout = Some(Duration::from_secs(IO_TIMEOUT_SECS)); // 变量 timeout
    let _ = stream.set_read_timeout(timeout); // 变量 _
    let _ = stream.set_write_timeout(timeout); // 变量 _
    let Ok(reader_stream) = stream.try_clone() else { // 绑定变量 Ok
        // 变量 Ok
        return; // 返回
    }; // 块结束
    let mut reader = BufReader::new(reader_stream); // 变量 reader
    let mut first = String::new(); // 变量 first
    let read = reader // 变量 read
        .by_ref() // 语句
        .take((MAX_REQUEST_LINE + 1) as u64) // 语句
        .read_line(&mut first); // 语句
    if read.is_err() || read.unwrap_or(0) == 0 { // 条件判断
        // 条件分支
        return; // 返回
    } // 块结束
    if first.len() > MAX_REQUEST_LINE || !first.ends_with('\n') { // 条件判断
        // 条件分支
        write_response( // 调用 write_response
            &mut stream, // 执行语句
            431, // 执行语句
            &[], // 执行语句
            r#"{"error":"request line too large"}"#, // 执行语句
        ); // 调用 write_response
        return; // 返回
    } // 块结束
    let mut parts = first.split_whitespace(); // 变量 parts
    let method = parts.next().unwrap_or("GET").to_uppercase(); // 变量 method
    let target = parts.next().unwrap_or("/").to_string(); // 变量 target
    let path = target.split('?').next().unwrap_or("/").to_string(); // 变量 path
    if delay_ms > 0 { // 条件判断
        // 条件分支
        std::thread::sleep(Duration::from_millis(delay_ms)); // 调用 sleep
    } // 块结束
    let key = format!("{} {}", method, path); // 变量 key
    match routes.get(&key) { // 模式匹配分支
        // 分支匹配
        Some(route) => write_response(&mut stream, route.0, &route.1, &route.2), // 匹配分支
        None => { // 匹配分支处理
            // 匹配分支
            let body = serde_json::json!({"error": format!("no mock for {}", key)}).to_string(); // 变量 body
            write_response(&mut stream, 404, &[], &body); // 调用 write_response
        } // 块结束
    } // 块结束
} // 块结束

pub fn serve(collection_path: &str, port: u16, delay_ms: u64) -> Result<()> { // 定义公开函数 serve
    // 函数 serve
    serve_on(collection_path, "127.0.0.1", port, delay_ms) // 调用 serve_on
} // 块结束

pub fn serve_on(collection_path: &str, bind_addr: &str, port: u16, delay_ms: u64) -> Result<()> { // 定义公开函数 serve_on
    // 函数 serve_on
    let text = std::fs::read_to_string(collection_path).context("read collection")?; // 变量 text
    let c: Collection = serde_json::from_str(&text).context("parse collection")?; // 变量 c
    let mut routes = HashMap::new(); // 变量 routes
    walk(&c.item, &mut routes); // 调用 walk
    let routes = Arc::new(routes); // 变量 routes
    let listener = TcpListener::bind((bind_addr, port)) // 变量 listener
        .with_context(|| format!("bind {}:{}", bind_addr, port))?; // 语句
    let local = listener.local_addr().context("mock local address")?; // 变量 local
    println!( // 输出控制台信息
        // 语句
        "mock server listening on http://{}  ({} routes from '{}')", // 语句
        local,                                                       // 语句
        routes.len(),                                                // 语句
        c.info.name                                                  // 语句
    ); // 块结束
    if !local.ip().is_loopback() { // 条件判断
        // 条件分支
        eprintln!("warning: mock server is reachable from the network; it has no authentication"); // 输出控制台信息
        // 语句
    } // 块结束
    for r in routes.keys() { // 遍历循环
        // 循环
        println!("  {}", r); // 语句
    } // 块结束
    let active = Arc::new(AtomicUsize::new(0)); // 变量 active
    for stream in listener.incoming() { // 遍历循环
        // 循环
        if let Ok(s) = stream { // 模式匹配条件分支
            // 条件分支
            let routes = routes.clone(); // 变量 routes
            let active = active.clone(); // 变量 active
            let count = active.fetch_add(1, Ordering::AcqRel) + 1; // 变量 count
            if count > MAX_CONNECTIONS { // 条件判断
                // 条件分支
                active.fetch_sub(1, Ordering::AcqRel); // 语句
                let mut s = s; // 变量 s
                write_response(&mut s, 503, &[], r#"{"error":"too many mock connections"}"#); // 调用 write_response
                continue; // 语句
            } // 块结束
            let guard = ConnectionGuard(active.clone()); // 变量 guard
            let builder = std::thread::Builder::new().name("pmrs-mock".to_string()); // 变量 builder
            if let Err(_) = builder.spawn(move || { // 模式匹配条件分支
                // 条件分支
                let _guard = guard; // 变量 _guard
                handle(s, routes, delay_ms); // 调用 handle
            }) { // 执行语句
                // 语句
                active.fetch_sub(1, Ordering::AcqRel); // 语句
            } // 块结束
        } // 块结束
    } // 块结束
    Ok(()) // 调用 Ok
} // 块结束
