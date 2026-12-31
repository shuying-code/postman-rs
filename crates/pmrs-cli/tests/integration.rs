use pmrs_application::runner; // 引入模块 pmrs_application::runner
use pmrs_domain::model::*; // 引入模块 pmrs_domain::model::*
use pmrs_domain::variables::VarContext; // 引入模块 pmrs_domain::variables::VarContext
use pmrs_infra_http::http; // 引入模块 pmrs_infra_http::http
use std::io::{Read, Write}; // 引入模块 std::io::
use std::net::TcpListener; // 引入模块 std::net::TcpListener
use std::thread; // 引入模块 std::thread

/// Spin up a tiny HTTP/1.1 server that answers a few requests, then returns its port.（中文说明：返回、服务端）
fn start_server(conns: usize) -> u16 { // 定义函数 start_server
    let listener = TcpListener::bind("127.0.0.1:0").unwrap(); // 绑定变量 listener
    let port = listener.local_addr().unwrap().port(); // 绑定变量 port
    thread::spawn(move || { // 字段/参数 thread
        for _ in 0..conns { // 遍历循环
            if let Ok((mut stream, _)) = listener.accept() { // 模式匹配条件分支
                let mut buf = [0u8; 4096]; // 声明可变变量 buf
                let n = stream.read(&mut buf).unwrap_or(0); // 绑定变量 n
                let req = String::from_utf8_lossy(&buf[..n]).to_string(); // 绑定变量 req
                let first = req.lines().next().unwrap_or(""); // 绑定变量 first
                let resp: String = if first.contains("/hello") { // 绑定变量 resp
                    let body = "hello world"; // 绑定变量 body
                    format!( // 格式化字符串
                        "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", // 执行语句
                        body.len(), // 执行语句
                        body // 执行语句
                    ) // 结束代码块
                } else if first.contains("/users") { // 否则若满足条件
                    let body = r#"{"id":"abc","ok":true}"#; // 绑定变量 body
                    format!( // 格式化字符串
                        "HTTP/1.1 201 Created\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", // 执行语句
                        body.len(), // 执行语句
                        body // 执行语句
                    ) // 结束代码块
                } else { // 否则分支
                    let body = "not found"; // 绑定变量 body
                    format!( // 格式化字符串
                        "HTTP/1.1 404 Not Found\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", // 执行语句
                        body.len(), // 执行语句
                        body // 执行语句
                    ) // 结束代码块
                }; // 结束代码块
                let _ = stream.write_all(resp.as_bytes()); // 绑定变量 _
            } // 结束代码块
        } // 结束代码块
    }); // 结束代码块
    port // 执行语句
} // 结束代码块

fn demo_collection(base: &str) -> Collection { // 定义函数 demo_collection
    Collection { // 构造或分支 Collection
        info: CollectionInfo { // 字段/参数 info
            name: "it".into(), // 字段/参数 name
            ..Default::default() // 链式调用
        }, // 结束代码块
        variable: vec![Variable { // 字段/参数 variable
            key: "baseUrl".into(), // 字段/参数 key
            value: serde_json::json!(base), // 字段/参数 value
            enabled: Some(true), // 字段/参数 enabled
            ..Default::default() // 链式调用
        }], // 执行语句
        item: vec![ // 字段/参数 item
            Item { // 构造或分支 Item
                name: "hello".into(), // 字段/参数 name
                request: Some(Request { // 字段/参数 request
                    method: "GET".into(), // 字段/参数 method
                    url: UrlSpec::new("{{baseUrl}}/hello"), // 字段/参数 url
                    ..Default::default() // 链式调用
                }), // 执行语句
                ..Default::default() // 链式调用
            }, // 结束代码块
            Item { // 构造或分支 Item
                name: "create".into(), // 字段/参数 name
                request: Some(Request { // 字段/参数 request
                    method: "POST".into(), // 字段/参数 method
                    url: UrlSpec::new("{{baseUrl}}/users"), // 字段/参数 url
                    body: Some(Body { // 字段/参数 body
                        mode: "raw".into(), // 字段/参数 mode
                        raw: Some("{\"name\":\"z\"}".into()), // 字段/参数 raw
                        ..Default::default() // 链式调用
                    }), // 执行语句
                    tests: vec![ // 字段/参数 tests
                        TestAssertion { // 构造或分支 TestAssertion
                            kind: "status".into(), // 字段/参数 kind
                            equals: Some(serde_json::json!(201)), // 字段/参数 equals
                            ..Default::default() // 链式调用
                        }, // 结束代码块
                        TestAssertion { // 构造或分支 TestAssertion
                            kind: "json_path".into(), // 字段/参数 kind
                            path: Some("ok".into()), // 字段/参数 path
                            equals: Some(serde_json::json!(true)), // 字段/参数 equals
                            ..Default::default() // 链式调用
                        }, // 结束代码块
                    ], // 结束代码块
                    ..Default::default() // 链式调用
                }), // 执行语句
                ..Default::default() // 链式调用
            }, // 结束代码块
        ], // 结束代码块
        ..Default::default() // 链式调用
    } // 结束代码块
} // 结束代码块

#[test] // 单元测试用例标记
fn send_single_request() { // 定义函数 send_single_request
    let port = start_server(1); // 绑定变量 port
    let mut ctx = VarContext::new(); // 声明可变变量 ctx
    let mut m = std::collections::HashMap::new(); // 声明可变变量 m
    m.insert("baseUrl".to_string(), format!("http://127.0.0.1:{}", port)); // 执行语句
    ctx.push_high(m); // 执行语句
    let req = Request { // 绑定变量 req
        method: "GET".into(), // 字段/参数 method
        url: UrlSpec::new("{{baseUrl}}/hello"), // 字段/参数 url
        ..Default::default() // 链式调用
    }; // 结束代码块
    let rec = http::execute(&req, &ctx, 5).unwrap(); // 绑定变量 rec
    assert_eq!(rec.code, 200); // 断言校验结果
    assert!(rec.body.contains("hello world")); // 断言校验结果
} // 结束代码块

#[test] // 单元测试用例标记
fn run_collection_end_to_end() { // 定义函数 run_collection_end_to_end
    let port = start_server(2); // 绑定变量 port
    let base = format!("http://127.0.0.1:{}", port); // 绑定变量 base
    let c = demo_collection(&base); // 绑定变量 c
    let summary = runner::run_collection(&c, None, 1, vec![], 0, 5); // 绑定变量 summary
    assert_eq!(summary.total, 2); // 断言校验结果
    assert_eq!( // 断言校验结果
        summary.failed, // 执行语句
        0, // 执行语句
        "results: {:?}", // 执行语句
        summary // 执行语句
            .results // 调用方法 results
            .iter() // 调用方法 iter
            .map(|r| (&r.name, r.code, r.passed)) // 映射转换值
            .collect::<Vec<_>>() // 收集为集合
    ); // 执行语句
} // 结束代码块

/// 验证 P3-1 脚本引擎在集合运行器中的端到端集成：
/// 前置脚本写入变量并用于 URL 解析；测试脚本执行 pm.test 断言。
#[test] // 单元测试用例标记
fn run_collection_with_pm_scripts() { // 定义函数 run_collection_with_pm_scripts
    let port = start_server(1); // 绑定变量 port
    let base = format!("http://127.0.0.1:{}", port); // 绑定变量 base
    let c = Collection { // 绑定变量 c
        info: CollectionInfo { name: "scripts".into(), ..Default::default() }, // 字段/参数 info
        variable: vec![Variable { // 字段/参数 variable
            key: "baseUrl".into(), // 字段/参数 key
            value: serde_json::json!(base), // 字段/参数 value
            enabled: Some(true), // 字段/参数 enabled
            ..Default::default() // 链式调用
        }], // 执行语句
        item: vec![Item { // 字段/参数 item
            name: "scripted".into(), // 字段/参数 name
            request: Some(Request { // 字段/参数 request
                method: "GET".into(), // 字段/参数 method
                // 路径变量 path 由前置脚本写入
                url: UrlSpec::new("{{baseUrl}}/{{path}}"), // 字段/参数 url
                ..Default::default() // 链式调用
            }), // 执行语句
            event: vec![ // 字段/参数 event
                Event { // 构造或分支 Event
                    listen: "prerequest".into(), // 字段/参数 listen
                    script: Some(Script { // 字段/参数 script
                        exec: vec!["pm.environment.set(\"path\", \"users\");".into()], // 字段/参数 exec
                        kind: None, // 字段/参数 kind
                    }), // 执行语句
                }, // 结束代码块
                Event { // 构造或分支 Event
                    listen: "test".into(), // 字段/参数 listen
                    script: Some(Script { // 字段/参数 script
                        exec: vec![ // 字段/参数 exec
                            "pm.test(\"status 201\", function () { pm.response.to.have.status(201); });".into(), // 执行语句
                            "pm.test(\"ok true\", function () { pm.expect(pm.response.json().ok).to.eql(true); });".into(), // 执行语句
                        ], // 结束代码块
                        kind: None, // 字段/参数 kind
                    }), // 执行语句
                }, // 结束代码块
            ], // 结束代码块
            ..Default::default() // 链式调用
        }], // 执行语句
        ..Default::default() // 链式调用
    }; // 结束代码块
    let summary = runner::run_collection(&c, None, 1, vec![], 0, 5); // 绑定变量 summary
    assert_eq!(summary.total, 1); // 断言校验结果
    assert_eq!( // 断言校验结果
        summary.results[0].code, // 执行语句
        Some(201), // 构造有值选项
        "前置脚本应把 {{path}} 解析为 users" // 执行语句
    ); // 执行语句
    let names: Vec<(String, bool)> = summary.results[0] // 绑定变量 names
        .tests // 调用方法 tests
        .iter() // 调用方法 iter
        .map(|t| (t.name.clone(), t.passed)) // 映射转换值
        .collect(); // 收集为集合
    assert!( // 断言校验结果
        names.iter().any(|(n, p)| n == "status 201" && *p), // 执行语句
        "tests: {:?}", // 执行语句
        names // 执行语句
    ); // 执行语句
    assert!( // 断言校验结果
        names.iter().any(|(n, p)| n == "ok true" && *p), // 执行语句
        "tests: {:?}", // 执行语句
        names // 执行语句
    ); // 执行语句
    assert_eq!(summary.failed, 0, "tests: {:?}", names); // 断言校验结果
} // 结束代码块
