#![windows_subsystem = "windows"]
//! pmrs-gui — thin eframe window host and async `mpsc` worker dispatcher.
//! Delegates all UI rendering to `pmrs-ui` and all IO/network/script/runner work
//! to `pmrs-application`, `pmrs-script`, `pmrs-infra-http`, and `pmrs-infra-realtime`.

use eframe::egui;
use pmrs_application::import_export;
use pmrs_application::runner::{self, RunOptions};
use pmrs_domain::codegen;
use pmrs_domain::model::{Collection, CollectionInfo, Environment, Item, Variable};
use pmrs_domain::variables::VarContext;
use pmrs_domain::{AssertionResult, ResponseRecord, ScriptTestResult};
use pmrs_infra_http::{http, storage};
use pmrs_infra_realtime::ws;
use pmrs_script::{scripting, tests_engine};
use pmrs_ui::{
    apply_theme, bg_side, file_name, flatten, raw_lang_label, value_str, GuiAction, GuiApp,
    HeaderRow, KVRow, Tab,
};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc;

type HttpResult = (
    Result<ResponseRecord, String>,
    Vec<ScriptTestResult>,
    Vec<AssertionResult>,
);

struct PmrsHost {
    ui: GuiApp,
    http_rxs: HashMap<usize, mpsc::Receiver<HttpResult>>,
    run_rx: Option<mpsc::Receiver<String>>,
    ws_rx: Option<mpsc::Receiver<Result<Vec<String>, String>>>,
}

fn theme_pref_path() -> PathBuf {
    storage::home().join("gui_theme.txt")
}

fn initial_theme() -> usize {
    if let Ok(s) = std::env::var("PMRS_GUI_THEME") {
        if let Ok(n) = s.trim().parse::<usize>() {
            return n.min(7);
        }
    }
    std::fs::read_to_string(theme_pref_path())
        .ok()
        .and_then(|s| s.trim().parse::<usize>().ok())
        .map(|n| n.min(7))
        .unwrap_or(0)
}

fn save_theme(idx: usize) {
    let _ = std::fs::create_dir_all(storage::home());
    let _ = std::fs::write(theme_pref_path(), idx.to_string());
}

fn ctx_from(coll: Option<&Collection>, env: Option<&Environment>) -> VarContext {
    let mut ctx = VarContext::new();
    let mut push_vars = |vars: &[Variable]| {
        let mut m = HashMap::new();
        for v in vars {
            if v.enabled == Some(false) {
                continue;
            }
            if !v.key.trim().is_empty() {
                m.insert(v.key.clone(), value_str(&v.value));
            }
        }
        if !m.is_empty() {
            ctx.scopes.push(m);
        }
    };
    if let Some(e) = env {
        push_vars(&e.values);
    }
    if let Some(c) = coll {
        push_vars(&c.variable);
    }
    if let Ok(g) = storage::load_globals() {
        push_vars(&g.values);
    }
    ctx
}

impl PmrsHost {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let theme_idx = initial_theme();
        let ui = GuiApp::new(&cc.egui_ctx, theme_idx);
        apply_theme(&cc.egui_ctx, theme_idx);
        let mut host = Self {
            ui,
            http_rxs: HashMap::new(),
            run_rx: None,
            ws_rx: None,
        };
        let initial = host.ui.drain_actions();
        for a in initial {
            host.handle_action(a, &cc.egui_ctx);
        }
        host
    }

    fn poll_channels(&mut self) {
        let mut got_new = false;
        let mut done_tabs = Vec::new();
        for (&tab_idx, rx) in &self.http_rxs {
            match rx.try_recv() {
                Ok((Ok(resp), script_results, assertion_results)) => {
                    if let Some(tab) = self.ui.tabs.get_mut(tab_idx) {
                        tab.status =
                            format!("{} {} ({} ms)", resp.code, resp.status, resp.elapsed_ms);
                        tab.body_view = resp.body.clone();
                        tab.response = Some(resp.clone());
                        tab.script_results = script_results.clone();
                        tab.assertion_results = assertion_results;
                        tab.inflight = false;
                        let ts = chrono::Local::now().format("%H:%M:%S").to_string();
                        self.ui.console.push(format!(
                            "[{}] {} {} → {} {} ({} ms)",
                            ts, tab.method, tab.url, resp.code, resp.status, resp.elapsed_ms
                        ));
                        for tr in &script_results {
                            self.ui.console.push(format!(
                                "[{}] 测试{}：{}",
                                ts,
                                if tr.passed { "通过" } else { "失败" },
                                tr.name
                            ));
                        }
                    }
                    got_new = true;
                    done_tabs.push(tab_idx);
                }
                Ok((Err(e), _, _)) => {
                    if let Some(tab) = self.ui.tabs.get_mut(tab_idx) {
                        tab.error = Some(e);
                        tab.status = "请求失败".into();
                        tab.script_results.clear();
                        tab.assertion_results.clear();
                        tab.inflight = false;
                    }
                    done_tabs.push(tab_idx);
                }
                Err(mpsc::TryRecvError::Empty) => {}
                Err(mpsc::TryRecvError::Disconnected) => {
                    if let Some(tab) = self.ui.tabs.get_mut(tab_idx) {
                        tab.inflight = false;
                    }
                    done_tabs.push(tab_idx);
                }
            }
        }
        for idx in done_tabs {
            self.http_rxs.remove(&idx);
        }
        if got_new {
            self.ui.history = storage::read_history().unwrap_or_default();
        }
        if let Some(rx) = &self.run_rx {
            match rx.try_recv() {
                Ok(msg) => {
                    self.ui.run_result = msg;
                    self.ui.run_inflight = false;
                    self.run_rx = None;
                }
                Err(mpsc::TryRecvError::Empty) => {}
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.ui.run_inflight = false;
                    self.run_rx = None;
                }
            }
        }
        if let Some(rx) = &self.ws_rx {
            match rx.try_recv() {
                Ok(Ok(lines)) => {
                    self.ui.ws_log = lines.join("\n");
                    self.ui.ws_busy = false;
                    self.ws_rx = None;
                }
                Ok(Err(e)) => {
                    self.ui.ws_log = format!("错误：{}", e);
                    self.ui.ws_busy = false;
                    self.ws_rx = None;
                }
                Err(mpsc::TryRecvError::Empty) => {}
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.ui.ws_busy = false;
                    self.ws_rx = None;
                }
            }
        }
    }

    fn handle_action(&mut self, action: GuiAction, ctx: &egui::Context) {
        match action {
            GuiAction::SendActive { tab_idx } => self.send_active(tab_idx, ctx),
            GuiAction::CancelTab { tab_idx } => {
                self.http_rxs.remove(&tab_idx);
            }
            GuiAction::PopulateEventTests { tab_idx, events } => {
                if let Some(tab) = self.ui.tabs.get_mut(tab_idx) {
                    let extracted = tests_engine::extract_from_events(&events);
                    tab.tests.extend(extracted);
                    tab.tests_text = serde_json::to_string_pretty(&tab.tests).unwrap_or_default();
                }
            }
            GuiAction::SaveActive => self.save_active(),
            GuiAction::SaveResponseToFile { body } => self.save_response_to_file(&body),
            GuiAction::ExportSelected => self.export_selected(),
            GuiAction::ImportNow => self.import_now(),
            GuiAction::RunCurrentCollection => self.run_current_collection(),
            GuiAction::SaveCodegenToFile => self.save_codegen_to_file(),
            GuiAction::SaveCurl { tab_idx } => self.save_curl(tab_idx),
            GuiAction::ImportCurlToTab => self.import_curl_to_tab(),
            GuiAction::SendWs => self.send_ws(),
            GuiAction::RefreshAll => self.refresh_all(),
            GuiAction::LoadRequests => self.load_requests(),
            GuiAction::CreateCollection => self.create_collection(),
            GuiAction::DeleteCollection => self.delete_collection(),
            GuiAction::SaveTree => self.save_tree(),
            GuiAction::LoadEnv { path } => self.load_env(path),
            GuiAction::SaveEnv => self.save_env(),
            GuiAction::LoadGlobals => self.load_globals(),
            GuiAction::SaveGlobals => self.save_globals(),
            GuiAction::RefreshCookies => {
                self.ui.cookies_snapshot = http::cookies_dump();
            }
            GuiAction::CookieSet { host, name, value } => {
                http::cookie_set(&host, &name, &value);
                self.ui.cookies_snapshot = http::cookies_dump();
                ctx.request_repaint();
            }
            GuiAction::CookieDelete { host, name } => {
                http::cookie_delete(&host, &name);
                self.ui.cookies_snapshot = http::cookies_dump();
                ctx.request_repaint();
            }
            GuiAction::CookieClear => {
                http::cookie_clear();
                self.ui.cookies_snapshot = http::cookies_dump();
                ctx.request_repaint();
            }
            GuiAction::SaveTheme(idx) => save_theme(idx),
        }
    }

    fn refresh_all(&mut self) {
        self.ui.coll_files = storage::list_collections().unwrap_or_default();
        self.ui.env_files = storage::list_environments().unwrap_or_default();
        self.ui.history = storage::read_history().unwrap_or_default();
        if self.ui.coll_sel >= self.ui.coll_files.len() {
            self.ui.coll_sel = 0;
        }
        self.load_requests();
    }

    fn load_requests(&mut self) {
        self.ui.requests.clear();
        self.ui.tree = None;
        self.ui.tree_file = None;
        if let Some(path) = self.ui.coll_files.get(self.ui.coll_sel) {
            if let Ok(text) = std::fs::read_to_string(path) {
                if let Ok(c) = serde_json::from_str::<Collection>(&text) {
                    flatten(&c.item, "", &mut self.ui.requests);
                    self.ui.tree = Some(c);
                    self.ui.tree_file = Some(path.clone());
                }
            }
        }
    }

    fn send_active(&mut self, tab_idx: usize, ctx: &egui::Context) {
        let env_path = self.ui.env_files.get(self.ui.env_sel).cloned();
        let coll_path = self.ui.coll_files.get(self.ui.coll_sel).cloned();
        let global_timeout = self.ui.timeout;
        let Some(tab) = self.ui.tabs.get_mut(tab_idx) else {
            return;
        };
        if tab.inflight {
            return;
        }
        let req = tab.build_request();
        let cfg = http::NetConfig {
            timeout_secs: tab.req_timeout.trim().parse::<u64>().unwrap_or(global_timeout),
            connect_timeout_secs: None,
            follow_redirects: Some(tab.follow_redirects),
            max_redirects: None,
            proxy: if tab.proxy.trim().is_empty() {
                None
            } else {
                Some(tab.proxy.trim().to_string())
            },
            insecure: tab.insecure,
            client_cert: if tab.client_cert.trim().is_empty() {
                None
            } else {
                Some(tab.client_cert.trim().to_string())
            },
            client_key: if tab.client_key.trim().is_empty() {
                None
            } else {
                Some(tab.client_key.trim().to_string())
            },
            max_response_bytes: None,
        };
        let (tx, rx) = mpsc::channel();
        self.http_rxs.insert(tab_idx, rx);
        tab.inflight = true;
        tab.error = None;
        tab.script_results.clear();
        tab.assertion_results.clear();
        tab.status = "发送中…".into();
        let pre_script = tab.pre_script.clone();
        let test_script = tab.test_script.clone();
        let tests = tab.tests.clone();
        let item_path = tab.item_path.clone();
        let auth_kind = tab.auth_kind.clone();
        let method_s = tab.method.clone();
        let url_s = tab.url.clone();
        self.ui.console.push(format!(
            "[{}] → {} {}",
            chrono::Local::now().format("%H:%M:%S"),
            method_s,
            url_s
        ));
        let ctx2 = ctx.clone();
        std::thread::spawn(move || {
            let coll = coll_path
                .and_then(|p| std::fs::read_to_string(p).ok())
                .and_then(|t| serde_json::from_str::<Collection>(&t).ok());
            let env = env_path
                .and_then(|p| std::fs::read_to_string(p).ok())
                .and_then(|t| serde_json::from_str::<Environment>(&t).ok());
            let mut vars = ctx_from(coll.as_ref(), env.as_ref());
            let mut req = req;
            let mut pre_script = pre_script;
            let mut test_script = test_script;
            if let (Some(c), Some(path)) = (coll.as_ref(), item_path.as_ref()) {
                let (inh_auth, inh_vars, inh_events) = pmrs_ui::collect_inherited(c, path);
                if req.auth.is_none() && (auth_kind == "none" || auth_kind == "inherit") {
                    req.auth = inh_auth;
                }
                if !inh_vars.is_empty() {
                    let idx = 1.min(vars.scopes.len());
                    vars.scopes.insert(idx, inh_vars);
                }
                let inh_pre = scripting::scripts_of(&inh_events, "prerequest");
                if !inh_pre.trim().is_empty() {
                    pre_script = format!("{}\n{}", inh_pre, pre_script);
                }
                let inh_test = scripting::scripts_of(&inh_events, "test");
                if !inh_test.trim().is_empty() {
                    test_script = format!("{}\n{}", test_script, inh_test);
                }
            }
            if !pre_script.trim().is_empty() {
                let senv = scripting::ScriptEnv {
                    vars: vars.merged(),
                    iter: HashMap::new(),
                    method: req.method.clone(),
                    url: req.url.effective_url(),
                };
                let out = scripting::run_env(&pre_script, None, &senv);
                if !out.sets.is_empty() {
                    let mut map = HashMap::new();
                    for (_scope, k, v) in out.sets {
                        map.insert(k, v);
                    }
                    vars.push_high(map);
                }
            }
            let res = http::execute_cfg(&req, &vars, &cfg).map_err(|e| e.to_string());
            let (script_results, assertion_results) = match &res {
                Ok(resp) => {
                    let sr = if test_script.trim().is_empty() {
                        Vec::new()
                    } else {
                        let senv = scripting::ScriptEnv {
                            vars: vars.merged(),
                            iter: HashMap::new(),
                            method: req.method.clone(),
                            url: req.url.effective_url(),
                        };
                        scripting::run_env(&test_script, Some(resp), &senv).tests
                    };
                    let ar = tests_engine::evaluate(&tests, resp);
                    (sr, ar)
                }
                Err(_) => (Vec::new(), Vec::new()),
            };
            let _ = tx.send((res, script_results, assertion_results));
            ctx2.request_repaint();
        });
    }

    fn save_active(&mut self) {
        let active = self.ui.active;
        let req = self.ui.tabs[active].build_request();
        let tab_title = self.ui.tabs[active].title.clone();
        let tab_desc = self.ui.tabs[active].description.clone();
        let coll_name = {
            let s = self.ui.save_coll_name.trim();
            if s.is_empty() {
                self.ui
                    .coll_files
                    .get(self.ui.coll_sel)
                    .and_then(|p| p.file_stem().map(|x| x.to_string_lossy().to_string()))
                    .unwrap_or_else(|| "我的集合".to_string())
            } else {
                s.to_string()
            }
        };
        let req_name = {
            let s = self.ui.save_req_name.trim();
            if s.is_empty() {
                tab_title
            } else {
                s.to_string()
            }
        };
        let existing = self
            .ui
            .coll_files
            .iter()
            .find(|p| {
                p.file_stem().map(|x| x.to_string_lossy().to_string()) == Some(coll_name.clone())
            })
            .cloned();
        let mut coll = existing
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|t| serde_json::from_str::<Collection>(&t).ok())
            .unwrap_or_else(|| Collection {
                info: CollectionInfo {
                    name: coll_name.clone(),
                    postman_id: Some(uuid::Uuid::new_v4().to_string()),
                    schema: Some(
                        "https://schema.getpostman.com/json/collection/v2.1.0/collection.json"
                            .into(),
                    ),
                    description: None,
                },
                ..Default::default()
            });
        coll.item.push(Item {
            name: req_name.clone(),
            request: Some(req),
            description: if tab_desc.trim().is_empty() {
                None
            } else {
                Some(serde_json::Value::String(tab_desc))
            },
            ..Default::default()
        });
        match storage::save_collection(&coll) {
            Ok(p) => {
                self.ui.message = format!(
                    "已保存请求「{}」到集合「{}」→ {}",
                    req_name,
                    coll_name,
                    p.display()
                );
                self.refresh_all();
            }
            Err(e) => self.ui.message = format!("保存失败：{}", e),
        }
    }

    fn save_response_to_file(&mut self, body: &str) {
        let path: PathBuf = if self.ui.resp_save_path.trim().is_empty() {
            let dir = storage::home().join("downloads");
            let _ = std::fs::create_dir_all(&dir);
            dir.join(format!(
                "response_{}.txt",
                chrono::Local::now().format("%Y%m%d_%H%M%S")
            ))
        } else {
            PathBuf::from(self.ui.resp_save_path.trim())
        };
        match std::fs::write(&path, body) {
            Ok(_) => self.ui.message = format!("响应已保存 → {}", path.display()),
            Err(e) => self.ui.message = format!("保存响应失败：{}", e),
        }
    }

    fn export_selected(&mut self) {
        let Some(path) = self.ui.coll_files.get(self.ui.coll_sel).cloned() else {
            self.ui.message = "没有可导出的集合".into();
            return;
        };
        let Some(mut coll) = std::fs::read_to_string(&path)
            .ok()
            .and_then(|t| serde_json::from_str::<Collection>(&t).ok())
        else {
            self.ui.message = "读取集合失败".into();
            return;
        };
        let out = if self.ui.export_path.trim().is_empty() {
            let stem = path
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            let dir = storage::home().join("exports");
            let _ = std::fs::create_dir_all(&dir);
            dir.join(format!("{}.json", stem))
        } else {
            PathBuf::from(self.ui.export_path.trim())
        };
        match import_export::export_collection(&mut coll) {
            Ok(text) => match std::fs::write(&out, text) {
                Ok(_) => self.ui.message = format!("已导出 → {}", out.display()),
                Err(e) => self.ui.message = format!("写入失败：{}", e),
            },
            Err(e) => self.ui.message = format!("导出失败：{}", e),
        }
    }

    fn import_now(&mut self) {
        let path = self.ui.import_path.trim().to_string();
        if path.is_empty() {
            self.ui.message = "请输入要导入的文件路径".into();
            return;
        }
        let fmt = self.ui.import_format.clone();
        match import_export::import_file(&path, &fmt) {
            Ok(import_export::Imported::Collection(c_box)) => {
                let mut c = *c_box;
                let name = c.info.name.clone();
                let existing = self
                    .ui
                    .coll_files
                    .iter()
                    .find(|p| {
                        p.file_stem().map(|x| x.to_string_lossy().to_string()) == Some(name.clone())
                    })
                    .cloned();
                if let Some(ep) = existing {
                    if let Ok(t) = std::fs::read_to_string(&ep) {
                        if let Ok(mut base) = serde_json::from_str::<Collection>(&t) {
                            import_export::merge_collections(&mut base, c);
                            c = base;
                            self.ui.message = format!("已合并导入集合「{}」", name);
                        }
                    }
                } else {
                    self.ui.message = format!("已导入集合「{}」", name);
                }
                match storage::save_collection(&c) {
                    Ok(p) => {
                        self.ui.message.push_str(&format!(" → {}", p.display()));
                        self.refresh_all();
                    }
                    Err(e) => self.ui.message = format!("保存失败：{}", e),
                }
            }
            Ok(import_export::Imported::Environment(e)) => {
                let name = e.name.clone();
                match storage::save_environment(&e) {
                    Ok(p) => {
                        self.ui.message = format!("已导入环境「{}」 → {}", name, p.display());
                        self.refresh_all();
                    }
                    Err(err) => self.ui.message = format!("保存环境失败：{}", err),
                }
            }
            Err(e) => self.ui.message = format!("导入失败：{}", e),
        }
    }

    fn run_current_collection(&mut self) {
        if self.ui.run_inflight {
            return;
        }
        let Some(path) = self.ui.coll_files.get(self.ui.coll_sel).cloned() else {
            self.ui.message = "没有可运行的集合".into();
            return;
        };
        let env_path = self.ui.env_files.get(self.ui.env_sel).cloned();
        let iterations = self.ui.run_iterations.max(1) as usize;
        let bail = self.ui.run_bail;
        let timeout = self.ui.timeout;
        let (tx, rx) = mpsc::channel();
        self.run_rx = Some(rx);
        self.ui.run_inflight = true;
        self.ui.run_result = "运行中…".into();
        std::thread::spawn(move || {
            let res = (|| -> Result<String, String> {
                let c: Collection = serde_json::from_str(
                    &std::fs::read_to_string(&path).map_err(|e| e.to_string())?,
                )
                .map_err(|e| e.to_string())?;
                let env = env_path
                    .and_then(|p| std::fs::read_to_string(p).ok())
                    .and_then(|t| serde_json::from_str::<Environment>(&t).ok());
                let summary = runner::run_collection_opts(
                    &c,
                    env.as_ref(),
                    iterations,
                    Vec::new(),
                    0,
                    timeout,
                    RunOptions {
                        folder: None,
                        bail,
                        report: None,
                    },
                );
                let mut out = format!(
                    "迭代 {} 次 · 总计 {} / 通过 {} / 失败 {}\n\n",
                    iterations, summary.total, summary.passed, summary.failed
                );
                for r in &summary.results {
                    let code = r.code.map(|c| c.to_string()).unwrap_or_else(|| "-".into());
                    out.push_str(&format!(
                        "{} {} {} [{}] {}ms {}\n",
                        if r.passed { "✓" } else { "✗" },
                        r.method,
                        r.url,
                        code,
                        r.elapsed_ms,
                        r.error
                            .as_ref()
                            .map(|e| format!("错误：{}", e))
                            .unwrap_or_default()
                    ));
                    for t in &r.tests {
                        out.push_str(&format!(
                            "    {} {}\n",
                            if t.passed { "· 通过" } else { "· 失败" },
                            t.name
                        ));
                    }
                }
                Ok(out)
            })();
            let _ = tx.send(res.unwrap_or_else(|e| format!("运行失败：{}", e)));
        });
    }

    fn save_codegen_to_file(&mut self) {
        let req = self.ui.tabs[self.ui.active].build_request();
        let code = match codegen::generate(&req, &self.ui.codegen_lang) {
            Ok(c) => c,
            Err(e) => {
                self.ui.message = format!("生成失败：{}", e);
                return;
            }
        };
        self.ui.codegen_out = code.clone();
        let dir = storage::home().join("exports");
        let _ = std::fs::create_dir_all(&dir);
        let ext = match self.ui.codegen_lang.as_str() {
            "curl" => "sh",
            "python" => "py",
            "js" | "nodejs" => "js",
            "go" => "go",
            "rust" => "rs",
            "java" => "java",
            "csharp" => "cs",
            "php" => "php",
            "ruby" => "rb",
            "powershell" => "ps1",
            "swift" => "swift",
            _ => "txt",
        };
        let path = dir.join(format!(
            "{}_{}.{}",
            self.ui.codegen_lang,
            chrono::Local::now().format("%Y%m%d_%H%M%S"),
            ext
        ));
        match std::fs::write(&path, code.as_bytes()) {
            Ok(_) => {
                self.ui.message = format!("已导出 {} → {}", self.ui.codegen_lang, path.display())
            }
            Err(e) => self.ui.message = format!("导出失败：{}", e),
        }
    }

    fn save_curl(&mut self, tab_idx: usize) {
        let Some(tab) = self.ui.tabs.get_mut(tab_idx) else {
            return;
        };
        let code = codegen::generate(&tab.build_request(), "curl").unwrap_or_default();
        let dir = storage::home().join("exports");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join(format!(
            "curl_{}.sh",
            chrono::Local::now().format("%Y%m%d_%H%M%S")
        ));
        match std::fs::write(&path, code.as_bytes()) {
            Ok(_) => tab.status = format!("已导出 cURL → {}", path.display()),
            Err(e) => tab.status = format!("导出失败：{}", e),
        }
    }

    fn create_collection(&mut self) {
        let name = if self.ui.coll_new_name.trim().is_empty() {
            "新建集合".to_string()
        } else {
            self.ui.coll_new_name.trim().to_string()
        };
        let c = Collection {
            info: CollectionInfo {
                name: name.clone(),
                postman_id: Some(uuid::Uuid::new_v4().to_string()),
                schema: Some(
                    "https://schema.getpostman.com/json/collection/v2.1.0/collection.json".into(),
                ),
                description: None,
            },
            ..Default::default()
        };
        match storage::save_collection(&c) {
            Ok(p) => {
                self.ui.message = format!("已新建集合：{}", name);
                self.ui.coll_new_name.clear();
                self.ui.coll_files = storage::list_collections().unwrap_or_default();
                if let Some(i) = self.ui.coll_files.iter().position(|x| x == &p) {
                    self.ui.coll_sel = i;
                }
                self.load_requests();
            }
            Err(e) => self.ui.message = format!("新建集合失败：{}", e),
        }
    }

    fn delete_collection(&mut self) {
        if let Some(path) = self.ui.coll_files.get(self.ui.coll_sel).cloned() {
            if std::fs::remove_file(&path).is_ok() {
                self.ui.message = "已删除集合".into();
                self.ui.coll_sel = 0;
                self.refresh_all();
            } else {
                self.ui.message = "删除集合失败".into();
            }
        }
    }

    fn save_tree(&mut self) {
        if let (Some(c), Some(path)) = (self.ui.tree.as_ref(), self.ui.tree_file.clone()) {
            match serde_json::to_string_pretty(c) {
                Ok(t) => {
                    if let Err(e) = std::fs::write(&path, t) {
                        self.ui.message = format!("保存集合失败：{}", e);
                        return;
                    }
                }
                Err(e) => {
                    self.ui.message = format!("序列化失败：{}", e);
                    return;
                }
            }
        } else {
            return;
        }
        self.ui.message = "已保存集合改动".into();
        let sel = self.ui.coll_sel;
        self.ui.coll_files = storage::list_collections().unwrap_or_default();
        self.ui.coll_sel = sel.min(self.ui.coll_files.len().saturating_sub(1));
        self.load_requests();
    }

    fn load_env(&mut self, path: PathBuf) {
        self.ui.env_edit = std::fs::read_to_string(&path)
            .ok()
            .and_then(|t| serde_json::from_str::<Environment>(&t).ok())
            .map(|e| {
                e.values
                    .iter()
                    .map(|v| (v.key.clone(), value_str(&v.value)))
                    .collect()
            })
            .unwrap_or_default();
    }

    fn save_env(&mut self) {
        if let Some(p) = self.ui.env_files.get(self.ui.env_sel).cloned() {
            let cur_stem = file_name(&p);
            let mut e = std::fs::read_to_string(&p)
                .ok()
                .and_then(|t| serde_json::from_str::<Environment>(&t).ok())
                .unwrap_or_default();
            e.values = self
                .ui
                .env_edit
                .iter()
                .filter(|(k, _)| !k.trim().is_empty())
                .map(|(k, v)| Variable {
                    key: k.clone(),
                    value: serde_json::Value::String(v.clone()),
                    typ: Some("default".into()),
                    enabled: Some(true),
                    description: None,
                })
                .collect();
            match storage::save_environment(&e) {
                Ok(_) => self.ui.message = format!("环境已保存：{}", cur_stem),
                Err(err) => self.ui.message = format!("保存失败：{}", err),
            }
        }
    }

    fn load_globals(&mut self) {
        self.ui.globals_edit = storage::load_globals()
            .unwrap_or_default()
            .values
            .iter()
            .map(|v| (v.key.clone(), value_str(&v.value)))
            .collect();
    }

    fn save_globals(&mut self) {
        let env = Environment {
            id: None,
            name: "globals".into(),
            scope: Some("globals".into()),
            values: self
                .ui
                .globals_edit
                .iter()
                .filter(|(k, _)| !k.trim().is_empty())
                .map(|(k, v)| Variable {
                    key: k.clone(),
                    value: serde_json::Value::String(v.clone()),
                    typ: Some("default".into()),
                    enabled: Some(true),
                    description: None,
                })
                .collect(),
        };
        match storage::save_globals(&env) {
            Ok(_) => {
                self.ui.message = "全局变量已保存".into();
                self.ui.globals_loaded = false;
            }
            Err(e) => self.ui.message = format!("保存失败：{}", e),
        }
    }

    fn import_curl_to_tab(&mut self) {
        let text = self.ui.curl_input.trim().to_string();
        if text.is_empty() {
            self.ui.message = "请先粘贴 cURL 命令".into();
            return;
        }
        let coll = import_export::import_curl(&text);
        let Some(item) = coll.item.into_iter().next() else {
            self.ui.message = "cURL 解析失败".into();
            return;
        };
        let Some(req) = item.request else {
            self.ui.message = "cURL 中未找到请求".into();
            return;
        };
        let n = self.ui.tabs.len() + 1;
        let mut tab = Tab::new(n);
        tab.title = "cURL 导入".into();
        tab.method = req.method.clone();
        tab.url = if req.url.raw.trim().is_empty() {
            req.url.effective_url()
        } else {
            req.url.raw.clone()
        };
        tab.params = pmrs_ui::state::parse_query(&tab.url);
        tab.path_rows = pmrs_ui::state::detect_path_vars(&tab.url);
        tab.hash = req.url.hash.clone().unwrap_or_default();
        tab.headers = req
            .header
            .iter()
            .map(|h| HeaderRow {
                key: h.key.clone(),
                value: h.value.clone(),
                disabled: h.disabled,
            })
            .collect();
        if tab.headers.is_empty() {
            tab.headers.push(HeaderRow::default());
        }
        tab.body_type = "none".into();
        if let Some(b) = &req.body {
            match b.mode.as_str() {
                "raw" => {
                    tab.body_type = "raw".into();
                    tab.body = b.raw.clone().unwrap_or_default();
                    let lang = b
                        .options
                        .as_ref()
                        .and_then(|o| o.get("raw"))
                        .and_then(|r| r.get("language"))
                        .and_then(|l| l.as_str())
                        .unwrap_or("json");
                    tab.raw_lang = raw_lang_label(lang).to_string();
                }
                "urlencoded" => {
                    tab.body_type = "x-www-form-urlencoded".into();
                    tab.url_rows = b
                        .urlencoded
                        .iter()
                        .map(|kv| KVRow {
                            key: kv.key.clone(),
                            value: kv.value.clone(),
                            disabled: kv.disabled,
                            is_file: false,
                        })
                        .collect();
                    if tab.url_rows.is_empty() {
                        tab.url_rows.push(KVRow::default());
                    }
                }
                "formdata" => {
                    tab.body_type = "form-data".into();
                    tab.form_rows = b
                        .formdata
                        .iter()
                        .map(|kv| {
                            let is_file = kv
                                .typ
                                .as_deref()
                                .map(|t| t.eq_ignore_ascii_case("file"))
                                .unwrap_or(false);
                            let value = if is_file {
                                kv.src
                                    .as_ref()
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_string()
                            } else {
                                kv.value.clone()
                            };
                            KVRow {
                                key: kv.key.clone(),
                                value,
                                disabled: kv.disabled,
                                is_file,
                            }
                        })
                        .collect();
                    if tab.form_rows.is_empty() {
                        tab.form_rows.push(KVRow::default());
                    }
                }
                "file" => {
                    tab.body_type = "binary".into();
                    tab.file_path = b
                        .file
                        .as_ref()
                        .and_then(|f| f.src.clone())
                        .unwrap_or_default();
                }
                _ => {}
            }
        }
        if let Some(a) = &req.auth {
            match a.kind.as_str() {
                "basic" => {
                    tab.auth_kind = "basic".into();
                    tab.auth_user = a.basic_user().unwrap_or("").to_string();
                    tab.auth_pass = a.basic_pass().unwrap_or("").to_string();
                }
                "bearer" => {
                    tab.auth_kind = "bearer".into();
                    tab.auth_token = a.bearer_token().unwrap_or("").to_string();
                }
                "apikey" => {
                    tab.auth_kind = "apikey".into();
                    tab.auth_key = a.apikey_key().unwrap_or("").to_string();
                    tab.auth_value = a.apikey_value().unwrap_or("").to_string();
                }
                _ => {}
            }
        }
        self.ui.tabs.push(tab);
        self.ui.active = self.ui.tabs.len() - 1;
        self.ui.message = "已从 cURL 导入为新标签".into();
    }

    fn send_ws(&mut self) {
        if self.ui.ws_url.trim().is_empty() {
            self.ui.message = "请输入 WebSocket 地址".into();
            return;
        }
        let mut headers = Vec::new();
        for line in self.ui.ws_headers.lines() {
            if let Some((k, v)) = line.split_once(':') {
                let (k, v) = (k.trim(), v.trim());
                if !k.is_empty() {
                    headers.push((k.to_string(), v.to_string()));
                }
            }
        }
        let cfg = ws::WsConfig {
            url: self.ui.ws_url.trim().to_string(),
            messages: self
                .ui
                .ws_send
                .lines()
                .filter(|l| !l.trim().is_empty())
                .map(|s| s.to_string())
                .collect(),
            listen: self.ui.ws_listen as usize,
            wait_ms: self.ui.ws_wait_ms,
            headers,
            subprotocol: if self.ui.ws_subprotocol.trim().is_empty() {
                None
            } else {
                Some(self.ui.ws_subprotocol.trim().to_string())
            },
            binary: self.ui.ws_binary,
        };
        let (tx, rx) = mpsc::channel();
        self.ws_rx = Some(rx);
        self.ui.ws_busy = true;
        self.ui.ws_log = "连接中…".into();
        std::thread::spawn(move || {
            let r = ws::run_collect(&cfg).map_err(|e| e.to_string());
            let _ = tx.send(r);
        });
    }
}

impl eframe::App for PmrsHost {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        bg_side().to_normalized_gamma_f32()
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_channels();
        self.ui.render(ctx);
        let actions = self.ui.drain_actions();
        for action in actions {
            self.handle_action(action, ctx);
        }
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1320.0, 880.0])
            .with_min_inner_size([960.0, 620.0])
            .with_title("pmrs — 本地 API 客户端"),
        ..Default::default()
    };
    eframe::run_native(
        "pmrs",
        options,
        Box::new(|cc| Ok(Box::new(PmrsHost::new(cc)))),
    )
}
