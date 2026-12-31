#![windows_subsystem = "windows"] // 包级编译属性
//! pmrs-gui — thin eframe window host and async `mpsc` worker dispatcher.（中文说明：同步、帧）
//! Delegates all UI rendering to `pmrs-ui` and all IO/network/script/runner work（中文说明）
//! to `pmrs-application`, `pmrs-script`, `pmrs-infra-http`, and `pmrs-infra-realtime`.（中文说明）

use eframe::egui; // 引入模块 eframe::egui
use pmrs_application::import_export; // 引入模块 pmrs_application::import_export
use pmrs_application::runner::{self, RunOptions}; // 引入模块 pmrs_application::runner::
use pmrs_domain::codegen; // 引入模块 pmrs_domain::codegen
use pmrs_domain::model::{Collection, CollectionInfo, Environment, Item, Variable}; // 引入模块 pmrs_domain::model::
use pmrs_domain::variables::VarContext; // 引入模块 pmrs_domain::variables::VarContext
use pmrs_domain::{AssertionResult, ResponseRecord, ScriptTestResult}; // 引入模块 pmrs_domain::
use pmrs_infra_http::{http, storage}; // 引入模块 pmrs_infra_http::
use pmrs_infra_realtime::ws; // 引入模块 pmrs_infra_realtime::ws
use pmrs_script::{scripting, tests_engine}; // 引入模块 pmrs_script::
use pmrs_ui::{ // 引入模块 pmrs_ui::
    apply_theme, bg_side, file_name, flatten, raw_lang_label, value_str, GuiAction, GuiApp, // 执行语句
    HeaderRow, KVRow, Tab, // 构造或分支 HeaderRow
}; // 结束代码块
use std::collections::HashMap; // 引入模块 std::collections::HashMap
use std::path::PathBuf; // 引入模块 std::path::PathBuf
use std::sync::mpsc; // 引入模块 std::sync::mpsc

type HttpResult = ( // 定义类型别名 HttpResult
    Result<ResponseRecord, String>, // 执行语句
    Vec<ScriptTestResult>, // 执行语句
    Vec<AssertionResult>, // 执行语句
); // 执行语句

struct PmrsHost { // 定义结构体 PmrsHost
    ui: GuiApp, // 字段/参数 ui
    http_rxs: HashMap<usize, mpsc::Receiver<HttpResult>>, // 字段/参数 http_rxs
    run_rx: Option<mpsc::Receiver<String>>, // 字段/参数 run_rx
    ws_rx: Option<mpsc::Receiver<Result<Vec<String>, String>>>, // 字段/参数 ws_rx
} // 结束代码块

fn theme_pref_path() -> PathBuf { // 定义函数 theme_pref_path
    storage::home().join("gui_theme.txt") // 字段/参数 storage
} // 结束代码块

fn initial_theme() -> usize { // 定义函数 initial_theme
    if let Ok(s) = std::env::var("PMRS_GUI_THEME") { // 模式匹配条件分支
        if let Ok(n) = s.trim().parse::<usize>() { // 模式匹配条件分支
            return n.min(7); // 返回结果
        } // 结束代码块
    } // 结束代码块
    std::fs::read_to_string(theme_pref_path()) // 字段/参数 std
        .ok() // 调用方法 ok
        .and_then(|s| s.trim().parse::<usize>().ok()) // 映射转换值
        .map(|n| n.min(7)) // 映射转换值
        .unwrap_or(0) // 调用方法 unwrap_or
} // 结束代码块

fn save_theme(idx: usize) { // 定义函数 save_theme
    let _ = std::fs::create_dir_all(storage::home()); // 绑定变量 _
    let _ = std::fs::write(theme_pref_path(), idx.to_string()); // 绑定变量 _
} // 结束代码块

fn ctx_from(coll: Option<&Collection>, env: Option<&Environment>) -> VarContext { // 定义函数 ctx_from
    let mut ctx = VarContext::new(); // 声明可变变量 ctx
    let mut push_vars = |vars: &[Variable]| { // 声明可变变量 push_vars
        let mut m = HashMap::new(); // 声明可变变量 m
        for v in vars { // 遍历循环
            if v.enabled == Some(false) { // 条件判断
                continue; // 跳过本轮继续循环
            } // 结束代码块
            if !v.key.trim().is_empty() { // 条件判断
                m.insert(v.key.clone(), value_str(&v.value)); // 执行语句
            } // 结束代码块
        } // 结束代码块
        if !m.is_empty() { // 条件判断
            ctx.scopes.push(m); // 执行语句
        } // 结束代码块
    }; // 结束代码块
    if let Some(e) = env { // 模式匹配条件分支
        push_vars(&e.values); // 调用 push_vars
    } // 结束代码块
    if let Some(c) = coll { // 模式匹配条件分支
        push_vars(&c.variable); // 调用 push_vars
    } // 结束代码块
    if let Ok(g) = storage::load_globals() { // 模式匹配条件分支
        push_vars(&g.values); // 调用 push_vars
    } // 结束代码块
    ctx // 执行语句
} // 结束代码块

impl PmrsHost { // 实现方法或特征
    fn new(cc: &eframe::CreationContext<'_>) -> Self { // 定义函数 new
        let theme_idx = initial_theme(); // 绑定变量 theme_idx
        let ui = GuiApp::new(&cc.egui_ctx, theme_idx); // 绑定变量 ui
        apply_theme(&cc.egui_ctx, theme_idx); // 调用 apply_theme
        let mut host = Self { // 声明可变变量 host
            ui, // 传入或列举 ui
            http_rxs: HashMap::new(), // 字段/参数 http_rxs
            run_rx: None, // 字段/参数 run_rx
            ws_rx: None, // 字段/参数 ws_rx
        }; // 结束代码块
        let initial = host.ui.drain_actions(); // 绑定变量 initial
        for a in initial { // 遍历循环
            host.handle_action(a, &cc.egui_ctx); // 执行语句
        } // 结束代码块
        host // 执行语句
    } // 结束代码块

    fn poll_channels(&mut self) { // 定义函数 poll_channels
        let mut got_new = false; // 声明可变变量 got_new
        let mut done_tabs = Vec::new(); // 声明可变变量 done_tabs
        for (&tab_idx, rx) in &self.http_rxs { // 遍历循环
            match rx.try_recv() { // 模式匹配分支
                Ok((Ok(resp), script_results, assertion_results)) => { // 返回成功结果
                    if let Some(tab) = self.ui.tabs.get_mut(tab_idx) { // 模式匹配条件分支
                        tab.status = // 赋值 tab.status
                            format!("{} {} ({} ms)", resp.code, resp.status, resp.elapsed_ms); // 格式化字符串
                        tab.body_view = resp.body.clone(); // 赋值 tab.body_view
                        tab.response = Some(resp.clone()); // 赋值 tab.response
                        tab.script_results = script_results.clone(); // 赋值 tab.script_results
                        tab.assertion_results = assertion_results; // 赋值 tab.assertion_results
                        tab.inflight = false; // 赋值 tab.inflight
                        let ts = chrono::Local::now().format("%H:%M:%S").to_string(); // 绑定变量 ts
                        self.ui.console.push(format!( // 执行语句
                            "[{}] {} {} → {} {} ({} ms)", // 执行语句
                            ts, tab.method, tab.url, resp.code, resp.status, resp.elapsed_ms // 执行语句
                        )); // 执行语句
                        for tr in &script_results { // 遍历循环
                            self.ui.console.push(format!( // 执行语句
                                "[{}] 测试{}：{}", // 执行语句
                                ts, // 传入或列举 ts
                                if tr.passed { "通过" } else { "失败" }, // 条件判断
                                tr.name // 执行语句
                            )); // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                    got_new = true; // 赋值 got_new
                    done_tabs.push(tab_idx); // 执行语句
                } // 结束代码块
                Ok((Err(e), _, _)) => { // 返回成功结果
                    if let Some(tab) = self.ui.tabs.get_mut(tab_idx) { // 模式匹配条件分支
                        tab.error = Some(e); // 赋值 tab.error
                        tab.status = "请求失败".into(); // 赋值 tab.status
                        tab.script_results.clear(); // 执行语句
                        tab.assertion_results.clear(); // 执行语句
                        tab.inflight = false; // 赋值 tab.inflight
                    } // 结束代码块
                    done_tabs.push(tab_idx); // 执行语句
                } // 结束代码块
                Err(mpsc::TryRecvError::Empty) => {} // 返回错误结果
                Err(mpsc::TryRecvError::Disconnected) => { // 返回错误结果
                    if let Some(tab) = self.ui.tabs.get_mut(tab_idx) { // 模式匹配条件分支
                        tab.inflight = false; // 赋值 tab.inflight
                    } // 结束代码块
                    done_tabs.push(tab_idx); // 执行语句
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        for idx in done_tabs { // 遍历循环
            self.http_rxs.remove(&idx); // 执行语句
        } // 结束代码块
        if got_new { // 条件判断
            self.ui.history = storage::read_history().unwrap_or_default(); // 赋值 self.ui.history
        } // 结束代码块
        if let Some(rx) = &self.run_rx { // 模式匹配条件分支
            match rx.try_recv() { // 模式匹配分支
                Ok(msg) => { // 返回成功结果
                    self.ui.run_result = msg; // 赋值 self.ui.run_result
                    self.ui.run_inflight = false; // 赋值 self.ui.run_inflight
                    self.run_rx = None; // 赋值 self.run_rx
                } // 结束代码块
                Err(mpsc::TryRecvError::Empty) => {} // 返回错误结果
                Err(mpsc::TryRecvError::Disconnected) => { // 返回错误结果
                    self.ui.run_inflight = false; // 赋值 self.ui.run_inflight
                    self.run_rx = None; // 赋值 self.run_rx
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        if let Some(rx) = &self.ws_rx { // 模式匹配条件分支
            match rx.try_recv() { // 模式匹配分支
                Ok(Ok(lines)) => { // 返回成功结果
                    self.ui.ws_log = lines.join("\n"); // 赋值 self.ui.ws_log
                    self.ui.ws_busy = false; // 赋值 self.ui.ws_busy
                    self.ws_rx = None; // 赋值 self.ws_rx
                } // 结束代码块
                Ok(Err(e)) => { // 返回成功结果
                    self.ui.ws_log = format!("错误：{}", e); // 赋值 self.ui.ws_log
                    self.ui.ws_busy = false; // 赋值 self.ui.ws_busy
                    self.ws_rx = None; // 赋值 self.ws_rx
                } // 结束代码块
                Err(mpsc::TryRecvError::Empty) => {} // 返回错误结果
                Err(mpsc::TryRecvError::Disconnected) => { // 返回错误结果
                    self.ui.ws_busy = false; // 赋值 self.ui.ws_busy
                    self.ws_rx = None; // 赋值 self.ws_rx
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    fn handle_action(&mut self, action: GuiAction, ctx: &egui::Context) { // 定义函数 handle_action
        match action { // 模式匹配分支
            GuiAction::SendActive { tab_idx } => self.send_active(tab_idx, ctx), // 匹配分支处理
            GuiAction::CancelTab { tab_idx } => { // 匹配分支处理
                self.http_rxs.remove(&tab_idx); // 执行语句
            } // 结束代码块
            GuiAction::PopulateEventTests { tab_idx, events } => { // 匹配分支处理
                if let Some(tab) = self.ui.tabs.get_mut(tab_idx) { // 模式匹配条件分支
                    let extracted = tests_engine::extract_from_events(&events); // 绑定变量 extracted
                    tab.tests.extend(extracted); // 执行语句
                    tab.tests_text = serde_json::to_string_pretty(&tab.tests).unwrap_or_default(); // 赋值 tab.tests_text
                } // 结束代码块
            } // 结束代码块
            GuiAction::SaveActive => self.save_active(), // 匹配分支处理
            GuiAction::SaveResponseToFile { body } => self.save_response_to_file(&body), // 匹配分支处理
            GuiAction::ExportSelected => self.export_selected(), // 匹配分支处理
            GuiAction::ImportNow => self.import_now(), // 匹配分支处理
            GuiAction::RunCurrentCollection => self.run_current_collection(), // 匹配分支处理
            GuiAction::SaveCodegenToFile => self.save_codegen_to_file(), // 匹配分支处理
            GuiAction::SaveCurl { tab_idx } => self.save_curl(tab_idx), // 匹配分支处理
            GuiAction::ImportCurlToTab => self.import_curl_to_tab(), // 匹配分支处理
            GuiAction::SendWs => self.send_ws(), // 匹配分支处理
            GuiAction::RefreshAll => self.refresh_all(), // 匹配分支处理
            GuiAction::LoadRequests => self.load_requests(), // 匹配分支处理
            GuiAction::CreateCollection => self.create_collection(), // 匹配分支处理
            GuiAction::DeleteCollection => self.delete_collection(), // 匹配分支处理
            GuiAction::SaveTree => self.save_tree(), // 匹配分支处理
            GuiAction::LoadEnv { path } => self.load_env(path), // 匹配分支处理
            GuiAction::SaveEnv => self.save_env(), // 匹配分支处理
            GuiAction::LoadGlobals => self.load_globals(), // 匹配分支处理
            GuiAction::SaveGlobals => self.save_globals(), // 匹配分支处理
            GuiAction::RefreshCookies => { // 匹配分支处理
                self.ui.cookies_snapshot = http::cookies_dump(); // 赋值 self.ui.cookies_snapshot
            } // 结束代码块
            GuiAction::CookieSet { host, name, value } => { // 匹配分支处理
                http::cookie_set(&host, &name, &value); // 字段/参数 http
                self.ui.cookies_snapshot = http::cookies_dump(); // 赋值 self.ui.cookies_snapshot
                ctx.request_repaint(); // 执行语句
            } // 结束代码块
            GuiAction::CookieDelete { host, name } => { // 匹配分支处理
                http::cookie_delete(&host, &name); // 字段/参数 http
                self.ui.cookies_snapshot = http::cookies_dump(); // 赋值 self.ui.cookies_snapshot
                ctx.request_repaint(); // 执行语句
            } // 结束代码块
            GuiAction::CookieClear => { // 匹配分支处理
                http::cookie_clear(); // 字段/参数 http
                self.ui.cookies_snapshot = http::cookies_dump(); // 赋值 self.ui.cookies_snapshot
                ctx.request_repaint(); // 执行语句
            } // 结束代码块
            GuiAction::SaveTheme(idx) => save_theme(idx), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    fn refresh_all(&mut self) { // 定义函数 refresh_all
        self.ui.coll_files = storage::list_collections().unwrap_or_default(); // 赋值 self.ui.coll_files
        self.ui.env_files = storage::list_environments().unwrap_or_default(); // 赋值 self.ui.env_files
        self.ui.history = storage::read_history().unwrap_or_default(); // 赋值 self.ui.history
        if self.ui.coll_sel >= self.ui.coll_files.len() { // 条件判断
            self.ui.coll_sel = 0; // 赋值 self.ui.coll_sel
        } // 结束代码块
        self.load_requests(); // 调用 load_requests
    } // 结束代码块

    fn load_requests(&mut self) { // 定义函数 load_requests
        self.ui.requests.clear(); // 执行语句
        self.ui.tree = None; // 赋值 self.ui.tree
        self.ui.tree_file = None; // 赋值 self.ui.tree_file
        if let Some(path) = self.ui.coll_files.get(self.ui.coll_sel) { // 模式匹配条件分支
            if let Ok(text) = std::fs::read_to_string(path) { // 模式匹配条件分支
                if let Ok(c) = serde_json::from_str::<Collection>(&text) { // 模式匹配条件分支
                    flatten(&c.item, "", &mut self.ui.requests); // 调用 flatten
                    self.ui.tree = Some(c); // 赋值 self.ui.tree
                    self.ui.tree_file = Some(path.clone()); // 赋值 self.ui.tree_file
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    fn send_active(&mut self, tab_idx: usize, ctx: &egui::Context) { // 定义函数 send_active
        let env_path = self.ui.env_files.get(self.ui.env_sel).cloned(); // 绑定变量 env_path
        let coll_path = self.ui.coll_files.get(self.ui.coll_sel).cloned(); // 绑定变量 coll_path
        let global_timeout = self.ui.timeout; // 绑定变量 global_timeout
        let Some(tab) = self.ui.tabs.get_mut(tab_idx) else { // 绑定变量 Some
            return; // 返回结果
        }; // 结束代码块
        if tab.inflight { // 条件判断
            return; // 返回结果
        } // 结束代码块
        let req = tab.build_request(); // 绑定变量 req
        let cfg = http::NetConfig { // 绑定变量 cfg
            timeout_secs: tab.req_timeout.trim().parse::<u64>().unwrap_or(global_timeout), // 字段/参数 timeout_secs
            connect_timeout_secs: None, // 字段/参数 connect_timeout_secs
            follow_redirects: Some(tab.follow_redirects), // 字段/参数 follow_redirects
            max_redirects: None, // 字段/参数 max_redirects
            proxy: if tab.proxy.trim().is_empty() { // 字段/参数 proxy
                None // 空选项值
            } else { // 否则分支
                Some(tab.proxy.trim().to_string()) // 构造有值选项
            }, // 结束代码块
            insecure: tab.insecure, // 字段/参数 insecure
            client_cert: if tab.client_cert.trim().is_empty() { // 字段/参数 client_cert
                None // 空选项值
            } else { // 否则分支
                Some(tab.client_cert.trim().to_string()) // 构造有值选项
            }, // 结束代码块
            client_key: if tab.client_key.trim().is_empty() { // 字段/参数 client_key
                None // 空选项值
            } else { // 否则分支
                Some(tab.client_key.trim().to_string()) // 构造有值选项
            }, // 结束代码块
            max_response_bytes: None, // 字段/参数 max_response_bytes
        }; // 结束代码块
        let (tx, rx) = mpsc::channel(); // 解构绑定变量
        self.http_rxs.insert(tab_idx, rx); // 执行语句
        tab.inflight = true; // 赋值 tab.inflight
        tab.error = None; // 赋值 tab.error
        tab.script_results.clear(); // 执行语句
        tab.assertion_results.clear(); // 执行语句
        tab.status = "发送中…".into(); // 赋值 tab.status
        let pre_script = tab.pre_script.clone(); // 绑定变量 pre_script
        let test_script = tab.test_script.clone(); // 绑定变量 test_script
        let tests = tab.tests.clone(); // 绑定变量 tests
        let item_path = tab.item_path.clone(); // 绑定变量 item_path
        let auth_kind = tab.auth_kind.clone(); // 绑定变量 auth_kind
        let method_s = tab.method.clone(); // 绑定变量 method_s
        let url_s = tab.url.clone(); // 绑定变量 url_s
        self.ui.console.push(format!( // 执行语句
            "[{}] → {} {}", // 执行语句
            chrono::Local::now().format("%H:%M:%S"), // 字段/参数 chrono
            method_s, // 传入或列举 method_s
            url_s // 执行语句
        )); // 执行语句
        let ctx2 = ctx.clone(); // 绑定变量 ctx2
        std::thread::spawn(move || { // 字段/参数 std
            let coll = coll_path // 绑定变量 coll
                .and_then(|p| std::fs::read_to_string(p).ok()) // 映射转换值
                .and_then(|t| serde_json::from_str::<Collection>(&t).ok()); // 映射转换值
            let env = env_path // 绑定变量 env
                .and_then(|p| std::fs::read_to_string(p).ok()) // 映射转换值
                .and_then(|t| serde_json::from_str::<Environment>(&t).ok()); // 映射转换值
            let mut vars = ctx_from(coll.as_ref(), env.as_ref()); // 声明可变变量 vars
            let mut req = req; // 声明可变变量 req
            let mut pre_script = pre_script; // 声明可变变量 pre_script
            let mut test_script = test_script; // 声明可变变量 test_script
            if let (Some(c), Some(path)) = (coll.as_ref(), item_path.as_ref()) { // 模式匹配条件分支
                let (inh_auth, inh_vars, inh_events) = pmrs_ui::collect_inherited(c, path); // 解构绑定变量
                if req.auth.is_none() && (auth_kind == "none" || auth_kind == "inherit") { // 条件判断
                    req.auth = inh_auth; // 赋值 req.auth
                } // 结束代码块
                if !inh_vars.is_empty() { // 条件判断
                    let idx = 1.min(vars.scopes.len()); // 绑定变量 idx
                    vars.scopes.insert(idx, inh_vars); // 执行语句
                } // 结束代码块
                let inh_pre = scripting::scripts_of(&inh_events, "prerequest"); // 绑定变量 inh_pre
                if !inh_pre.trim().is_empty() { // 条件判断
                    pre_script = format!("{}\n{}", inh_pre, pre_script); // 赋值 pre_script
                } // 结束代码块
                let inh_test = scripting::scripts_of(&inh_events, "test"); // 绑定变量 inh_test
                if !inh_test.trim().is_empty() { // 条件判断
                    test_script = format!("{}\n{}", test_script, inh_test); // 赋值 test_script
                } // 结束代码块
            } // 结束代码块
            if !pre_script.trim().is_empty() { // 条件判断
                let senv = scripting::ScriptEnv { // 绑定变量 senv
                    vars: vars.merged(), // 字段/参数 vars
                    iter: HashMap::new(), // 字段/参数 iter
                    method: req.method.clone(), // 字段/参数 method
                    url: req.url.effective_url(), // 字段/参数 url
                }; // 结束代码块
                let out = scripting::run_env(&pre_script, None, &senv); // 绑定变量 out
                if !out.sets.is_empty() { // 条件判断
                    let mut map = HashMap::new(); // 声明可变变量 map
                    for (_scope, k, v) in out.sets { // 遍历循环
                        map.insert(k, v); // 执行语句
                    } // 结束代码块
                    vars.push_high(map); // 执行语句
                } // 结束代码块
            } // 结束代码块
            let res = http::execute_cfg(&req, &vars, &cfg).map_err(|e| e.to_string()); // 绑定变量 res
            let (script_results, assertion_results) = match &res { // 解构绑定变量
                Ok(resp) => { // 返回成功结果
                    let sr = if test_script.trim().is_empty() { // 绑定变量 sr
                        Vec::new() // 执行语句
                    } else { // 否则分支
                        let senv = scripting::ScriptEnv { // 绑定变量 senv
                            vars: vars.merged(), // 字段/参数 vars
                            iter: HashMap::new(), // 字段/参数 iter
                            method: req.method.clone(), // 字段/参数 method
                            url: req.url.effective_url(), // 字段/参数 url
                        }; // 结束代码块
                        scripting::run_env(&test_script, Some(resp), &senv).tests // 字段/参数 scripting
                    }; // 结束代码块
                    let ar = tests_engine::evaluate(&tests, resp); // 绑定变量 ar
                    (sr, ar) // 执行语句
                } // 结束代码块
                Err(_) => (Vec::new(), Vec::new()), // 返回错误结果
            }; // 结束代码块
            let _ = tx.send((res, script_results, assertion_results)); // 绑定变量 _
            ctx2.request_repaint(); // 执行语句
        }); // 结束代码块
    } // 结束代码块

    fn save_active(&mut self) { // 定义函数 save_active
        let active = self.ui.active; // 绑定变量 active
        let req = self.ui.tabs[active].build_request(); // 绑定变量 req
        let tab_title = self.ui.tabs[active].title.clone(); // 绑定变量 tab_title
        let tab_desc = self.ui.tabs[active].description.clone(); // 绑定变量 tab_desc
        let coll_name = { // 绑定变量 coll_name
            let s = self.ui.save_coll_name.trim(); // 绑定变量 s
            if s.is_empty() { // 条件判断
                self.ui // 执行语句
                    .coll_files // 调用方法 coll_files
                    .get(self.ui.coll_sel) // 调用方法 get
                    .and_then(|p| p.file_stem().map(|x| x.to_string_lossy().to_string())) // 映射转换值
                    .unwrap_or_else(|| "我的集合".to_string()) // 调用方法 unwrap_or_else
            } else { // 否则分支
                s.to_string() // 执行语句
            } // 结束代码块
        }; // 结束代码块
        let req_name = { // 绑定变量 req_name
            let s = self.ui.save_req_name.trim(); // 绑定变量 s
            if s.is_empty() { // 条件判断
                tab_title // 执行语句
            } else { // 否则分支
                s.to_string() // 执行语句
            } // 结束代码块
        }; // 结束代码块
        let existing = self // 绑定变量 existing
            .ui // 调用方法 ui
            .coll_files // 调用方法 coll_files
            .iter() // 调用方法 iter
            .find(|p| { // 调用方法 find
                p.file_stem().map(|x| x.to_string_lossy().to_string()) == Some(coll_name.clone()) // 执行语句
            }) // 结束代码块
            .cloned(); // 调用方法 cloned
        let mut coll = existing // 声明可变变量 coll
            .as_ref() // 调用方法 as_ref
            .and_then(|p| std::fs::read_to_string(p).ok()) // 映射转换值
            .and_then(|t| serde_json::from_str::<Collection>(&t).ok()) // 映射转换值
            .unwrap_or_else(|| Collection { // 调用方法 unwrap_or_else
                info: CollectionInfo { // 字段/参数 info
                    name: coll_name.clone(), // 字段/参数 name
                    postman_id: Some(uuid::Uuid::new_v4().to_string()), // 字段/参数 postman_id
                    schema: Some( // 字段/参数 schema
                        "https://schema.getpostman.com/json/collection/v2.1.0/collection.json" // 执行语句
                            .into(), // 类型/字符串转换
                    ), // 结束代码块
                    description: None, // 字段/参数 description
                }, // 结束代码块
                ..Default::default() // 链式调用
            }); // 结束代码块
        coll.item.push(Item { // 执行语句
            name: req_name.clone(), // 字段/参数 name
            request: Some(req), // 字段/参数 request
            description: if tab_desc.trim().is_empty() { // 字段/参数 description
                None // 空选项值
            } else { // 否则分支
                Some(serde_json::Value::String(tab_desc)) // 构造有值选项
            }, // 结束代码块
            ..Default::default() // 链式调用
        }); // 结束代码块
        match storage::save_collection(&coll) { // 模式匹配分支
            Ok(p) => { // 返回成功结果
                self.ui.message = format!( // 赋值 self.ui.message
                    "已保存请求「{}」到集合「{}」→ {}", // 执行语句
                    req_name, // 传入或列举 req_name
                    coll_name, // 传入或列举 coll_name
                    p.display() // 执行语句
                ); // 执行语句
                self.refresh_all(); // 调用 refresh_all
            } // 结束代码块
            Err(e) => self.ui.message = format!("保存失败：{}", e), // 返回错误结果
        } // 结束代码块
    } // 结束代码块

    fn save_response_to_file(&mut self, body: &str) { // 定义函数 save_response_to_file
        let path: PathBuf = if self.ui.resp_save_path.trim().is_empty() { // 绑定变量 path
            let dir = storage::home().join("downloads"); // 绑定变量 dir
            let _ = std::fs::create_dir_all(&dir); // 绑定变量 _
            dir.join(format!( // 执行语句
                "response_{}.txt", // 执行语句
                chrono::Local::now().format("%Y%m%d_%H%M%S") // 字段/参数 chrono
            )) // 执行语句
        } else { // 否则分支
            PathBuf::from(self.ui.resp_save_path.trim()) // 执行语句
        }; // 结束代码块
        match std::fs::write(&path, body) { // 模式匹配分支
            Ok(_) => self.ui.message = format!("响应已保存 → {}", path.display()), // 返回成功结果
            Err(e) => self.ui.message = format!("保存响应失败：{}", e), // 返回错误结果
        } // 结束代码块
    } // 结束代码块

    fn export_selected(&mut self) { // 定义函数 export_selected
        let Some(path) = self.ui.coll_files.get(self.ui.coll_sel).cloned() else { // 绑定变量 Some
            self.ui.message = "没有可导出的集合".into(); // 赋值 self.ui.message
            return; // 返回结果
        }; // 结束代码块
        let Some(mut coll) = std::fs::read_to_string(&path) // 绑定变量 Some
            .ok() // 调用方法 ok
            .and_then(|t| serde_json::from_str::<Collection>(&t).ok()) // 映射转换值
        else { // 否则分支
            self.ui.message = "读取集合失败".into(); // 赋值 self.ui.message
            return; // 返回结果
        }; // 结束代码块
        let out = if self.ui.export_path.trim().is_empty() { // 绑定变量 out
            let stem = path // 绑定变量 stem
                .file_stem() // 调用方法 file_stem
                .map(|s| s.to_string_lossy().to_string()) // 映射转换值
                .unwrap_or_default(); // 调用方法 unwrap_or_default
            let dir = storage::home().join("exports"); // 绑定变量 dir
            let _ = std::fs::create_dir_all(&dir); // 绑定变量 _
            dir.join(format!("{}.json", stem)) // 执行语句
        } else { // 否则分支
            PathBuf::from(self.ui.export_path.trim()) // 执行语句
        }; // 结束代码块
        match import_export::export_collection(&mut coll) { // 模式匹配分支
            Ok(text) => match std::fs::write(&out, text) { // 返回成功结果
                Ok(_) => self.ui.message = format!("已导出 → {}", out.display()), // 返回成功结果
                Err(e) => self.ui.message = format!("写入失败：{}", e), // 返回错误结果
            }, // 结束代码块
            Err(e) => self.ui.message = format!("导出失败：{}", e), // 返回错误结果
        } // 结束代码块
    } // 结束代码块

    fn import_now(&mut self) { // 定义函数 import_now
        let path = self.ui.import_path.trim().to_string(); // 绑定变量 path
        if path.is_empty() { // 条件判断
            self.ui.message = "请输入要导入的文件路径".into(); // 赋值 self.ui.message
            return; // 返回结果
        } // 结束代码块
        let fmt = self.ui.import_format.clone(); // 绑定变量 fmt
        match import_export::import_file(&path, &fmt) { // 模式匹配分支
            Ok(import_export::Imported::Collection(c_box)) => { // 返回成功结果
                let mut c = *c_box; // 声明可变变量 c
                let name = c.info.name.clone(); // 绑定变量 name
                let existing = self // 绑定变量 existing
                    .ui // 调用方法 ui
                    .coll_files // 调用方法 coll_files
                    .iter() // 调用方法 iter
                    .find(|p| { // 调用方法 find
                        p.file_stem().map(|x| x.to_string_lossy().to_string()) == Some(name.clone()) // 执行语句
                    }) // 结束代码块
                    .cloned(); // 调用方法 cloned
                if let Some(ep) = existing { // 模式匹配条件分支
                    if let Ok(t) = std::fs::read_to_string(&ep) { // 模式匹配条件分支
                        if let Ok(mut base) = serde_json::from_str::<Collection>(&t) { // 模式匹配条件分支
                            import_export::merge_collections(&mut base, c); // 字段/参数 import_export
                            c = base; // 赋值 c
                            self.ui.message = format!("已合并导入集合「{}」", name); // 赋值 self.ui.message
                        } // 结束代码块
                    } // 结束代码块
                } else { // 否则分支
                    self.ui.message = format!("已导入集合「{}」", name); // 赋值 self.ui.message
                } // 结束代码块
                match storage::save_collection(&c) { // 模式匹配分支
                    Ok(p) => { // 返回成功结果
                        self.ui.message.push_str(&format!(" → {}", p.display())); // 执行语句
                        self.refresh_all(); // 调用 refresh_all
                    } // 结束代码块
                    Err(e) => self.ui.message = format!("保存失败：{}", e), // 返回错误结果
                } // 结束代码块
            } // 结束代码块
            Ok(import_export::Imported::Environment(e)) => { // 返回成功结果
                let name = e.name.clone(); // 绑定变量 name
                match storage::save_environment(&e) { // 模式匹配分支
                    Ok(p) => { // 返回成功结果
                        self.ui.message = format!("已导入环境「{}」 → {}", name, p.display()); // 赋值 self.ui.message
                        self.refresh_all(); // 调用 refresh_all
                    } // 结束代码块
                    Err(err) => self.ui.message = format!("保存环境失败：{}", err), // 返回错误结果
                } // 结束代码块
            } // 结束代码块
            Err(e) => self.ui.message = format!("导入失败：{}", e), // 返回错误结果
        } // 结束代码块
    } // 结束代码块

    fn run_current_collection(&mut self) { // 定义函数 run_current_collection
        if self.ui.run_inflight { // 条件判断
            return; // 返回结果
        } // 结束代码块
        let Some(path) = self.ui.coll_files.get(self.ui.coll_sel).cloned() else { // 绑定变量 Some
            self.ui.message = "没有可运行的集合".into(); // 赋值 self.ui.message
            return; // 返回结果
        }; // 结束代码块
        let env_path = self.ui.env_files.get(self.ui.env_sel).cloned(); // 绑定变量 env_path
        let iterations = self.ui.run_iterations.max(1) as usize; // 绑定变量 iterations
        let bail = self.ui.run_bail; // 绑定变量 bail
        let timeout = self.ui.timeout; // 绑定变量 timeout
        let (tx, rx) = mpsc::channel(); // 解构绑定变量
        self.run_rx = Some(rx); // 赋值 self.run_rx
        self.ui.run_inflight = true; // 赋值 self.ui.run_inflight
        self.ui.run_result = "运行中…".into(); // 赋值 self.ui.run_result
        std::thread::spawn(move || { // 字段/参数 std
            let res = (|| -> Result<String, String> { // 绑定变量 res
                let c: Collection = serde_json::from_str( // 绑定变量 c
                    &std::fs::read_to_string(&path).map_err(|e| e.to_string())?, // 执行语句
                ) // 结束代码块
                .map_err(|e| e.to_string())?; // 错误处理与转换
                let env = env_path // 绑定变量 env
                    .and_then(|p| std::fs::read_to_string(p).ok()) // 映射转换值
                    .and_then(|t| serde_json::from_str::<Environment>(&t).ok()); // 映射转换值
                let summary = runner::run_collection_opts( // 绑定变量 summary
                    &c, // 执行语句
                    env.as_ref(), // 执行语句
                    iterations, // 传入或列举 iterations
                    Vec::new(), // 执行语句
                    0, // 执行语句
                    timeout, // 传入或列举 timeout
                    RunOptions { // 构造或分支 RunOptions
                        folder: None, // 字段/参数 folder
                        bail, // 传入或列举 bail
                        report: None, // 字段/参数 report
                    }, // 结束代码块
                ); // 执行语句
                let mut out = format!( // 声明可变变量 out
                    "迭代 {} 次 · 总计 {} / 通过 {} / 失败 {}\n\n", // 执行语句
                    iterations, summary.total, summary.passed, summary.failed // 执行语句
                ); // 执行语句
                for r in &summary.results { // 遍历循环
                    let code = r.code.map(|c| c.to_string()).unwrap_or_else(|| "-".into()); // 绑定变量 code
                    out.push_str(&format!( // 执行语句
                        "{} {} {} [{}] {}ms {}\n", // 执行语句
                        if r.passed { "✓" } else { "✗" }, // 条件判断
                        r.method, // 执行语句
                        r.url, // 执行语句
                        code, // 传入或列举 code
                        r.elapsed_ms, // 执行语句
                        r.error // 执行语句
                            .as_ref() // 调用方法 as_ref
                            .map(|e| format!("错误：{}", e)) // 映射转换值
                            .unwrap_or_default() // 调用方法 unwrap_or_default
                    )); // 执行语句
                    for t in &r.tests { // 遍历循环
                        out.push_str(&format!( // 执行语句
                            "    {} {}\n", // 执行语句
                            if t.passed { "· 通过" } else { "· 失败" }, // 条件判断
                            t.name // 执行语句
                        )); // 执行语句
                    } // 结束代码块
                } // 结束代码块
                Ok(out) // 返回成功结果
            })(); // 执行语句
            let _ = tx.send(res.unwrap_or_else(|e| format!("运行失败：{}", e))); // 绑定变量 _
        }); // 结束代码块
    } // 结束代码块

    fn save_codegen_to_file(&mut self) { // 定义函数 save_codegen_to_file
        let req = self.ui.tabs[self.ui.active].build_request(); // 绑定变量 req
        let code = match codegen::generate(&req, &self.ui.codegen_lang) { // 绑定变量 code
            Ok(c) => c, // 返回成功结果
            Err(e) => { // 返回错误结果
                self.ui.message = format!("生成失败：{}", e); // 赋值 self.ui.message
                return; // 返回结果
            } // 结束代码块
        }; // 结束代码块
        self.ui.codegen_out = code.clone(); // 赋值 self.ui.codegen_out
        let dir = storage::home().join("exports"); // 绑定变量 dir
        let _ = std::fs::create_dir_all(&dir); // 绑定变量 _
        let ext = match self.ui.codegen_lang.as_str() { // 绑定变量 ext
            "curl" => "sh", // 匹配分支处理
            "python" => "py", // 匹配分支处理
            "js" | "nodejs" => "js", // 匹配分支处理
            "go" => "go", // 匹配分支处理
            "rust" => "rs", // 匹配分支处理
            "java" => "java", // 匹配分支处理
            "csharp" => "cs", // 匹配分支处理
            "php" => "php", // 匹配分支处理
            "ruby" => "rb", // 匹配分支处理
            "powershell" => "ps1", // 匹配分支处理
            "swift" => "swift", // 匹配分支处理
            _ => "txt", // 匹配分支处理
        }; // 结束代码块
        let path = dir.join(format!( // 绑定变量 path
            "{}_{}.{}", // 执行语句
            self.ui.codegen_lang, // 执行语句
            chrono::Local::now().format("%Y%m%d_%H%M%S"), // 字段/参数 chrono
            ext // 执行语句
        )); // 执行语句
        match std::fs::write(&path, code.as_bytes()) { // 模式匹配分支
            Ok(_) => { // 返回成功结果
                self.ui.message = format!("已导出 {} → {}", self.ui.codegen_lang, path.display()) // 赋值 self.ui.message
            } // 结束代码块
            Err(e) => self.ui.message = format!("导出失败：{}", e), // 返回错误结果
        } // 结束代码块
    } // 结束代码块

    fn save_curl(&mut self, tab_idx: usize) { // 定义函数 save_curl
        let Some(tab) = self.ui.tabs.get_mut(tab_idx) else { // 绑定变量 Some
            return; // 返回结果
        }; // 结束代码块
        let code = codegen::generate(&tab.build_request(), "curl").unwrap_or_default(); // 绑定变量 code
        let dir = storage::home().join("exports"); // 绑定变量 dir
        let _ = std::fs::create_dir_all(&dir); // 绑定变量 _
        let path = dir.join(format!( // 绑定变量 path
            "curl_{}.sh", // 执行语句
            chrono::Local::now().format("%Y%m%d_%H%M%S") // 字段/参数 chrono
        )); // 执行语句
        match std::fs::write(&path, code.as_bytes()) { // 模式匹配分支
            Ok(_) => tab.status = format!("已导出 cURL → {}", path.display()), // 返回成功结果
            Err(e) => tab.status = format!("导出失败：{}", e), // 返回错误结果
        } // 结束代码块
    } // 结束代码块

    fn create_collection(&mut self) { // 定义函数 create_collection
        let name = if self.ui.coll_new_name.trim().is_empty() { // 绑定变量 name
            "新建集合".to_string() // 执行语句
        } else { // 否则分支
            self.ui.coll_new_name.trim().to_string() // 执行语句
        }; // 结束代码块
        let c = Collection { // 绑定变量 c
            info: CollectionInfo { // 字段/参数 info
                name: name.clone(), // 字段/参数 name
                postman_id: Some(uuid::Uuid::new_v4().to_string()), // 字段/参数 postman_id
                schema: Some( // 字段/参数 schema
                    "https://schema.getpostman.com/json/collection/v2.1.0/collection.json".into(), // 执行语句
                ), // 结束代码块
                description: None, // 字段/参数 description
            }, // 结束代码块
            ..Default::default() // 链式调用
        }; // 结束代码块
        match storage::save_collection(&c) { // 模式匹配分支
            Ok(p) => { // 返回成功结果
                self.ui.message = format!("已新建集合：{}", name); // 赋值 self.ui.message
                self.ui.coll_new_name.clear(); // 执行语句
                self.ui.coll_files = storage::list_collections().unwrap_or_default(); // 赋值 self.ui.coll_files
                if let Some(i) = self.ui.coll_files.iter().position(|x| x == &p) { // 模式匹配条件分支
                    self.ui.coll_sel = i; // 赋值 self.ui.coll_sel
                } // 结束代码块
                self.load_requests(); // 调用 load_requests
            } // 结束代码块
            Err(e) => self.ui.message = format!("新建集合失败：{}", e), // 返回错误结果
        } // 结束代码块
    } // 结束代码块

    fn delete_collection(&mut self) { // 定义函数 delete_collection
        if let Some(path) = self.ui.coll_files.get(self.ui.coll_sel).cloned() { // 模式匹配条件分支
            if std::fs::remove_file(&path).is_ok() { // 条件判断
                self.ui.message = "已删除集合".into(); // 赋值 self.ui.message
                self.ui.coll_sel = 0; // 赋值 self.ui.coll_sel
                self.refresh_all(); // 调用 refresh_all
            } else { // 否则分支
                self.ui.message = "删除集合失败".into(); // 赋值 self.ui.message
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    fn save_tree(&mut self) { // 定义函数 save_tree
        if let (Some(c), Some(path)) = (self.ui.tree.as_ref(), self.ui.tree_file.clone()) { // 模式匹配条件分支
            match serde_json::to_string_pretty(c) { // 模式匹配分支
                Ok(t) => { // 返回成功结果
                    if let Err(e) = std::fs::write(&path, t) { // 模式匹配条件分支
                        self.ui.message = format!("保存集合失败：{}", e); // 赋值 self.ui.message
                        return; // 返回结果
                    } // 结束代码块
                } // 结束代码块
                Err(e) => { // 返回错误结果
                    self.ui.message = format!("序列化失败：{}", e); // 赋值 self.ui.message
                    return; // 返回结果
                } // 结束代码块
            } // 结束代码块
        } else { // 否则分支
            return; // 返回结果
        } // 结束代码块
        self.ui.message = "已保存集合改动".into(); // 赋值 self.ui.message
        let sel = self.ui.coll_sel; // 绑定变量 sel
        self.ui.coll_files = storage::list_collections().unwrap_or_default(); // 赋值 self.ui.coll_files
        self.ui.coll_sel = sel.min(self.ui.coll_files.len().saturating_sub(1)); // 赋值 self.ui.coll_sel
        self.load_requests(); // 调用 load_requests
    } // 结束代码块

    fn load_env(&mut self, path: PathBuf) { // 定义函数 load_env
        self.ui.env_edit = std::fs::read_to_string(&path) // 赋值 self.ui.env_edit
            .ok() // 调用方法 ok
            .and_then(|t| serde_json::from_str::<Environment>(&t).ok()) // 映射转换值
            .map(|e| { // 映射转换值
                e.values // 执行语句
                    .iter() // 调用方法 iter
                    .map(|v| (v.key.clone(), value_str(&v.value))) // 映射转换值
                    .collect() // 收集为集合
            }) // 结束代码块
            .unwrap_or_default(); // 调用方法 unwrap_or_default
    } // 结束代码块

    fn save_env(&mut self) { // 定义函数 save_env
        if let Some(p) = self.ui.env_files.get(self.ui.env_sel).cloned() { // 模式匹配条件分支
            let cur_stem = file_name(&p); // 绑定变量 cur_stem
            let mut e = std::fs::read_to_string(&p) // 声明可变变量 e
                .ok() // 调用方法 ok
                .and_then(|t| serde_json::from_str::<Environment>(&t).ok()) // 映射转换值
                .unwrap_or_default(); // 调用方法 unwrap_or_default
            e.values = self // 赋值 e.values
                .ui // 调用方法 ui
                .env_edit // 调用方法 env_edit
                .iter() // 调用方法 iter
                .filter(|(k, _)| !k.trim().is_empty()) // 按条件过滤
                .map(|(k, v)| Variable { // 映射转换值
                    key: k.clone(), // 字段/参数 key
                    value: serde_json::Value::String(v.clone()), // 字段/参数 value
                    typ: Some("default".into()), // 字段/参数 typ
                    enabled: Some(true), // 字段/参数 enabled
                    description: None, // 字段/参数 description
                }) // 结束代码块
                .collect(); // 收集为集合
            match storage::save_environment(&e) { // 模式匹配分支
                Ok(_) => self.ui.message = format!("环境已保存：{}", cur_stem), // 返回成功结果
                Err(err) => self.ui.message = format!("保存失败：{}", err), // 返回错误结果
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    fn load_globals(&mut self) { // 定义函数 load_globals
        self.ui.globals_edit = storage::load_globals() // 赋值 self.ui.globals_edit
            .unwrap_or_default() // 调用方法 unwrap_or_default
            .values // 调用方法 values
            .iter() // 调用方法 iter
            .map(|v| (v.key.clone(), value_str(&v.value))) // 映射转换值
            .collect(); // 收集为集合
    } // 结束代码块

    fn save_globals(&mut self) { // 定义函数 save_globals
        let env = Environment { // 绑定变量 env
            id: None, // 字段/参数 id
            name: "globals".into(), // 字段/参数 name
            scope: Some("globals".into()), // 字段/参数 scope
            values: self // 字段/参数 values
                .ui // 调用方法 ui
                .globals_edit // 调用方法 globals_edit
                .iter() // 调用方法 iter
                .filter(|(k, _)| !k.trim().is_empty()) // 按条件过滤
                .map(|(k, v)| Variable { // 映射转换值
                    key: k.clone(), // 字段/参数 key
                    value: serde_json::Value::String(v.clone()), // 字段/参数 value
                    typ: Some("default".into()), // 字段/参数 typ
                    enabled: Some(true), // 字段/参数 enabled
                    description: None, // 字段/参数 description
                }) // 结束代码块
                .collect(), // 收集为集合
        }; // 结束代码块
        match storage::save_globals(&env) { // 模式匹配分支
            Ok(_) => { // 返回成功结果
                self.ui.message = "全局变量已保存".into(); // 赋值 self.ui.message
                self.ui.globals_loaded = false; // 赋值 self.ui.globals_loaded
            } // 结束代码块
            Err(e) => self.ui.message = format!("保存失败：{}", e), // 返回错误结果
        } // 结束代码块
    } // 结束代码块

    fn import_curl_to_tab(&mut self) { // 定义函数 import_curl_to_tab
        let text = self.ui.curl_input.trim().to_string(); // 绑定变量 text
        if text.is_empty() { // 条件判断
            self.ui.message = "请先粘贴 cURL 命令".into(); // 赋值 self.ui.message
            return; // 返回结果
        } // 结束代码块
        let coll = import_export::import_curl(&text); // 绑定变量 coll
        let Some(item) = coll.item.into_iter().next() else { // 绑定变量 Some
            self.ui.message = "cURL 解析失败".into(); // 赋值 self.ui.message
            return; // 返回结果
        }; // 结束代码块
        let Some(req) = item.request else { // 绑定变量 Some
            self.ui.message = "cURL 中未找到请求".into(); // 赋值 self.ui.message
            return; // 返回结果
        }; // 结束代码块
        let n = self.ui.tabs.len() + 1; // 绑定变量 n
        let mut tab = Tab::new(n); // 声明可变变量 tab
        tab.title = "cURL 导入".into(); // 赋值 tab.title
        tab.method = req.method.clone(); // 赋值 tab.method
        tab.url = if req.url.raw.trim().is_empty() { // 赋值 tab.url
            req.url.effective_url() // 执行语句
        } else { // 否则分支
            req.url.raw.clone() // 执行语句
        }; // 结束代码块
        tab.params = pmrs_ui::state::parse_query(&tab.url); // 赋值 tab.params
        tab.path_rows = pmrs_ui::state::detect_path_vars(&tab.url); // 赋值 tab.path_rows
        tab.hash = req.url.hash.clone().unwrap_or_default(); // 赋值 tab.hash
        tab.headers = req // 赋值 tab.headers
            .header // 调用方法 header
            .iter() // 调用方法 iter
            .map(|h| HeaderRow { // 映射转换值
                key: h.key.clone(), // 字段/参数 key
                value: h.value.clone(), // 字段/参数 value
                disabled: h.disabled, // 字段/参数 disabled
            }) // 结束代码块
            .collect(); // 收集为集合
        if tab.headers.is_empty() { // 条件判断
            tab.headers.push(HeaderRow::default()); // 执行语句
        } // 结束代码块
        tab.body_type = "none".into(); // 赋值 tab.body_type
        if let Some(b) = &req.body { // 模式匹配条件分支
            match b.mode.as_str() { // 模式匹配分支
                "raw" => { // 匹配分支处理
                    tab.body_type = "raw".into(); // 赋值 tab.body_type
                    tab.body = b.raw.clone().unwrap_or_default(); // 赋值 tab.body
                    let lang = b // 绑定变量 lang
                        .options // 调用方法 options
                        .as_ref() // 调用方法 as_ref
                        .and_then(|o| o.get("raw")) // 映射转换值
                        .and_then(|r| r.get("language")) // 映射转换值
                        .and_then(|l| l.as_str()) // 映射转换值
                        .unwrap_or("json"); // 调用方法 unwrap_or
                    tab.raw_lang = raw_lang_label(lang).to_string(); // 赋值 tab.raw_lang
                } // 结束代码块
                "urlencoded" => { // 匹配分支处理
                    tab.body_type = "x-www-form-urlencoded".into(); // 赋值 tab.body_type
                    tab.url_rows = b // 赋值 tab.url_rows
                        .urlencoded // 调用方法 urlencoded
                        .iter() // 调用方法 iter
                        .map(|kv| KVRow { // 映射转换值
                            key: kv.key.clone(), // 字段/参数 key
                            value: kv.value.clone(), // 字段/参数 value
                            disabled: kv.disabled, // 字段/参数 disabled
                            is_file: false, // 字段/参数 is_file
                        }) // 结束代码块
                        .collect(); // 收集为集合
                    if tab.url_rows.is_empty() { // 条件判断
                        tab.url_rows.push(KVRow::default()); // 执行语句
                    } // 结束代码块
                } // 结束代码块
                "formdata" => { // 匹配分支处理
                    tab.body_type = "form-data".into(); // 赋值 tab.body_type
                    tab.form_rows = b // 赋值 tab.form_rows
                        .formdata // 调用方法 formdata
                        .iter() // 调用方法 iter
                        .map(|kv| { // 映射转换值
                            let is_file = kv // 绑定变量 is_file
                                .typ // 调用方法 typ
                                .as_deref() // 调用方法 as_deref
                                .map(|t| t.eq_ignore_ascii_case("file")) // 映射转换值
                                .unwrap_or(false); // 调用方法 unwrap_or
                            let value = if is_file { // 绑定变量 value
                                kv.src // 执行语句
                                    .as_ref() // 调用方法 as_ref
                                    .and_then(|v| v.as_str()) // 映射转换值
                                    .unwrap_or("") // 调用方法 unwrap_or
                                    .to_string() // 类型/字符串转换
                            } else { // 否则分支
                                kv.value.clone() // 执行语句
                            }; // 结束代码块
                            KVRow { // 构造或分支 KVRow
                                key: kv.key.clone(), // 字段/参数 key
                                value, // 传入或列举 value
                                disabled: kv.disabled, // 字段/参数 disabled
                                is_file, // 传入或列举 is_file
                            } // 结束代码块
                        }) // 结束代码块
                        .collect(); // 收集为集合
                    if tab.form_rows.is_empty() { // 条件判断
                        tab.form_rows.push(KVRow::default()); // 执行语句
                    } // 结束代码块
                } // 结束代码块
                "file" => { // 匹配分支处理
                    tab.body_type = "binary".into(); // 赋值 tab.body_type
                    tab.file_path = b // 赋值 tab.file_path
                        .file // 调用方法 file
                        .as_ref() // 调用方法 as_ref
                        .and_then(|f| f.src.clone()) // 映射转换值
                        .unwrap_or_default(); // 调用方法 unwrap_or_default
                } // 结束代码块
                _ => {} // 匹配分支处理
            } // 结束代码块
        } // 结束代码块
        if let Some(a) = &req.auth { // 模式匹配条件分支
            match a.kind.as_str() { // 模式匹配分支
                "basic" => { // 匹配分支处理
                    tab.auth_kind = "basic".into(); // 赋值 tab.auth_kind
                    tab.auth_user = a.basic_user().unwrap_or("").to_string(); // 赋值 tab.auth_user
                    tab.auth_pass = a.basic_pass().unwrap_or("").to_string(); // 赋值 tab.auth_pass
                } // 结束代码块
                "bearer" => { // 匹配分支处理
                    tab.auth_kind = "bearer".into(); // 赋值 tab.auth_kind
                    tab.auth_token = a.bearer_token().unwrap_or("").to_string(); // 赋值 tab.auth_token
                } // 结束代码块
                "apikey" => { // 匹配分支处理
                    tab.auth_kind = "apikey".into(); // 赋值 tab.auth_kind
                    tab.auth_key = a.apikey_key().unwrap_or("").to_string(); // 赋值 tab.auth_key
                    tab.auth_value = a.apikey_value().unwrap_or("").to_string(); // 赋值 tab.auth_value
                } // 结束代码块
                _ => {} // 匹配分支处理
            } // 结束代码块
        } // 结束代码块
        self.ui.tabs.push(tab); // 执行语句
        self.ui.active = self.ui.tabs.len() - 1; // 赋值 self.ui.active
        self.ui.message = "已从 cURL 导入为新标签".into(); // 赋值 self.ui.message
    } // 结束代码块

    fn send_ws(&mut self) { // 定义函数 send_ws
        if self.ui.ws_url.trim().is_empty() { // 条件判断
            self.ui.message = "请输入 WebSocket 地址".into(); // 赋值 self.ui.message
            return; // 返回结果
        } // 结束代码块
        let mut headers = Vec::new(); // 声明可变变量 headers
        for line in self.ui.ws_headers.lines() { // 遍历循环
            if let Some((k, v)) = line.split_once(':') { // 模式匹配条件分支
                let (k, v) = (k.trim(), v.trim()); // 解构绑定变量
                if !k.is_empty() { // 条件判断
                    headers.push((k.to_string(), v.to_string())); // 执行语句
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        let cfg = ws::WsConfig { // 绑定变量 cfg
            url: self.ui.ws_url.trim().to_string(), // 字段/参数 url
            messages: self // 字段/参数 messages
                .ui // 调用方法 ui
                .ws_send // 调用方法 ws_send
                .lines() // 调用方法 lines
                .filter(|l| !l.trim().is_empty()) // 按条件过滤
                .map(|s| s.to_string()) // 映射转换值
                .collect(), // 收集为集合
            listen: self.ui.ws_listen as usize, // 字段/参数 listen
            wait_ms: self.ui.ws_wait_ms, // 字段/参数 wait_ms
            headers, // 传入或列举 headers
            subprotocol: if self.ui.ws_subprotocol.trim().is_empty() { // 字段/参数 subprotocol
                None // 空选项值
            } else { // 否则分支
                Some(self.ui.ws_subprotocol.trim().to_string()) // 构造有值选项
            }, // 结束代码块
            binary: self.ui.ws_binary, // 字段/参数 binary
        }; // 结束代码块
        let (tx, rx) = mpsc::channel(); // 解构绑定变量
        self.ws_rx = Some(rx); // 赋值 self.ws_rx
        self.ui.ws_busy = true; // 赋值 self.ui.ws_busy
        self.ui.ws_log = "连接中…".into(); // 赋值 self.ui.ws_log
        std::thread::spawn(move || { // 字段/参数 std
            let r = ws::run_collect(&cfg).map_err(|e| e.to_string()); // 绑定变量 r
            let _ = tx.send(r); // 绑定变量 _
        }); // 结束代码块
    } // 结束代码块
} // 结束代码块

impl eframe::App for PmrsHost { // 实现方法或特征
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] { // 定义函数 clear_color
        bg_side().to_normalized_gamma_f32() // 调用 bg_side
    } // 结束代码块

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) { // 定义函数 update
        self.poll_channels(); // 调用 poll_channels
        self.ui.render(ctx); // 执行语句
        let actions = self.ui.drain_actions(); // 绑定变量 actions
        for action in actions { // 遍历循环
            self.handle_action(action, ctx); // 调用 handle_action
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

fn main() -> eframe::Result<()> { // 定义函数 main
    let options = eframe::NativeOptions { // 绑定变量 options
        viewport: egui::ViewportBuilder::default() // 字段/参数 viewport
            .with_inner_size([1320.0, 880.0]) // 调用方法 with_inner_size
            .with_min_inner_size([960.0, 620.0]) // 调用方法 with_min_inner_size
            .with_title("pmrs — 本地 API 客户端"), // 调用方法 with_title
        ..Default::default() // 链式调用
    }; // 结束代码块
    eframe::run_native( // 字段/参数 eframe
        "pmrs", // 执行语句
        options, // 传入或列举 options
        Box::new(|cc| Ok(Box::new(PmrsHost::new(cc)))), // 执行语句
    ) // 结束代码块
} // 结束代码块
