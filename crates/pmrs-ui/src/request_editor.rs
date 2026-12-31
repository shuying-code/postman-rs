//! Request editor panels: URL bar, params, auth, headers, body, tests, scripts, settings, docs.（中文说明：请求、头部）
use crate::state::*; // 引入模块 crate::state::*
use crate::theme::*; // 引入模块 crate::theme::*
use egui::{Color32, RichText, Rounding, Stroke}; // 引入模块 egui::
use pmrs_domain::codegen; // 引入模块 pmrs_domain::codegen
use pmrs_domain::model::TestAssertion; // 引入模块 pmrs_domain::model::TestAssertion

impl GuiApp { // 实现方法或特征
    pub(crate) fn default_headers_for(method: &str) -> Vec<HeaderRow> { // 定义公开函数 default_headers_for
        // 函数 default_headers_for
        let m = method.to_uppercase(); // 变量 m
        let mut rows = Vec::new(); // 变量 rows
        if matches!(m.as_str(), "POST" | "PUT" | "PATCH" | "DELETE") { // 条件判断
            // 条件分支
            rows.push(HeaderRow { // 执行语句
                // 语句
                key: "Content-Type".into(),       // 字段 key
                value: "application/json".into(), // 字段 value
                disabled: false,                  // 字段 disabled
            }); // 语句
        } // 块结束
        rows.push(HeaderRow { // 执行语句
            // 语句
            key: "Accept".into(),             // 字段 key
            value: "application/json".into(), // 字段 value
            disabled: false,                  // 字段 disabled
        }); // 语句
        rows.push(HeaderRow::default()); // 语句
        rows // 语句
    } // 块结束


    pub(crate) fn ui_request_card(&mut self, ui: &mut egui::Ui) -> bool { // 定义公开函数 ui_request_card
        // 函数 ui_request_card
        let mut send = false; // 变量 send
        let active = self.active; // 变量 active
        let tab = &mut self.tabs[active]; // 变量 tab
        ui.horizontal(|ui| { // 执行语句
            // 语句
            egui::ComboBox::from_id_salt("method") // 调用 from_id_salt
                .width(92.0) // 语句
                .selected_text( // 调用方法 selected_text
                    // 语句
                    RichText::new(&tab.method) // 调用 new
                        .color(method_color(&tab.method)) // 语句
                        .size(13.0) // 语句
                        .strong(), // 语句
                ) // 块结束
                .show_ui(ui, |ui| { // 调用方法 show_ui
                    // 语句
                    for m in [ // 遍历循环
                        // 循环
                        "GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS", "COPY", // 执行语句
                        "LINK", // 语句
                        "UNLINK", "PURGE", "LOCK", "UNLOCK", "PROPFIND", "VIEW", // 执行语句
                        "TRACE", // 语句
                    ] { // 执行语句
                        // 语句
                        ui.selectable_value( // 执行语句
                            // 语句
                            &mut tab.method,                                  // 语句
                            m.to_string(),                                    // 语句
                            RichText::new(m).color(method_color(m)).strong(), // 字段 RichText
                        ); // 块结束
                    } // 块结束
                }); // 语句
            let url_w = (ui.available_width() - 262.0).max(160.0); // 变量 url_w
            let resp = egui::Frame::none() // 变量 resp
                .fill(mix(bg_panel(), text_primary(), 0.04)) // 语句
                .rounding(Rounding::same(R_MD)) // 语句
                .inner_margin(egui::Margin::symmetric(10.0, 6.0)) // 语句
                .show(ui, |ui| { // 调用方法 show
                    // 语句
                    ui.add( // 语句
                        egui::TextEdit::singleline(&mut tab.url) // 调用 singleline
                            .frame(false) // 语句
                            .desired_width(url_w) // 语句
                            .font(egui::TextStyle::Monospace) // 语句
                            .hint_text("https://api.example.com/path  （支持 {{变量}}）"), // 语句
                    ) // 块结束
                }) // 语句
                .inner; // 语句
            if resp.changed() { // 条件判断
                // 条件分支
                tab.params = parse_query(&tab.url); // 语句
                tab.path_rows = detect_path_vars(&tab.url); // 语句
            } // 块结束
              // 把「复制 / 导出 / 导入」等 cURL 相关操作收拢到一个下拉菜单，点击 cURL 按钮即可使用。
            let mut curl_copy = false; // 变量 curl_copy
            let mut curl_export = false; // 变量 curl_export
            let mut curl_import = false; // 变量 curl_import
            let curl_resp = ui // 变量 curl_resp
                .menu_button(RichText::new("cURL").color(brand()).strong(), |ui| { // 语句
                    ui.set_min_width(190.0); // 语句
                    if ui.button("复制当前请求为 cURL").clicked() { // 条件分支
                        curl_copy = true; // 语句
                        ui.close_menu(); // 语句
                    } // 块结束
                    if ui.button("导出为 cURL 脚本文件…").clicked() { // 条件分支
                        curl_export = true; // 语句
                        ui.close_menu(); // 语句
                    } // 块结束
                    ui.separator(); // 语句
                    if ui.button("从 cURL 导入（粘贴）…").clicked() { // 条件分支
                        curl_import = true; // 语句
                        ui.close_menu(); // 语句
                    } // 块结束
                }); // 语句
            curl_resp.response.on_hover_text("cURL：复制 / 导出 / 导入"); // 语句
            if curl_copy { // 条件判断
                // 条件分支
                let code = codegen::generate(&tab.build_request(), "curl").unwrap_or_default(); // 变量 code
                ui.output_mut(|o| o.copied_text = code); // 语句
                tab.status = "已复制 cURL 到剪贴板".into(); // 语句
            } // 块结束
            if curl_export { // 条件判断
                self.pending_actions.push(GuiAction::SaveCurl { tab_idx: active }); // 执行语句
            } // 结束代码块
            if curl_import { // 条件判断
                // 条件分支
                self.curl_import_open = true; // 语句
            } // 块结束
            let label = if tab.inflight { // 绑定变量 label
                "发送中…" // 执行语句
            } else { // 否则分支
                "发送" // 执行语句
            }; // 变量 label
            if ui // 条件分支
                .add_enabled( // 调用方法 add_enabled
                    // 语句
                    !tab.inflight, // 语句
                    egui::Button::new(RichText::new(label).color(Color32::WHITE).strong()) // 调用 new
                        .fill(send_blue()) // 语句
                        .rounding(Rounding::same(R_MD)) // 语句
                        .min_size(egui::vec2(96.0, 32.0)), // 语句
                ) // 块结束
                .clicked() // 调用方法 clicked
            // 语句
            { // 开始代码块
                // 语句
                send = true; // 语句
            } // 块结束
            if tab.inflight // 条件分支
                && ui // 语句
                    .add( // 语句
                        egui::Button::new( // 调用 new
                            RichText::new("取消").color(Color32::from_rgb(235, 32, 19)), // 字段 RichText
                        ) // 块结束
                        .fill(brand_soft()) // 语句
                        .rounding(Rounding::same(R_MD)) // 语句
                        .min_size(egui::vec2(64.0, 32.0)), // 语句
                    ) // 块结束
                    .clicked() // 调用方法 clicked
            // 语句
            { // 开始代码块
                // 语句
                self.pending_actions.push(GuiAction::CancelTab { tab_idx: active }); // 语句
                tab.inflight = false; // 语句
                tab.status = "已取消".into(); // 语句
            } // 块结束
        }); // 语句
        ui.add_space(6.0); // 语句
        underline_tabs( // 调用 underline_tabs
            // 调用 underline_tabs
            ui,                  // 语句
            &mut tab.req_subtab, // 语句
            &[ // 执行语句
                "参数", // 执行语句
                "授权", // 执行语句
                "请求头", // 执行语句
                "请求体", // 执行语句
                "测试", // 执行语句
                "脚本", // 执行语句
                "设置", // 执行语句
                "描述", // 执行语句
            ], // 语句
        ); // 块结束
        ui.add_space(2.0); // 语句
        let rect = ui.available_rect_before_wrap(); // 变量 rect
        ui.painter().hline( // 执行语句
            // 语句
            rect.left()..=rect.right(),     // 语句
            rect.top() + 1.0,               // 语句
            Stroke::new(1.0_f32, border()), // 字段 Stroke
        ); // 块结束
        ui.add_space(8.0); // 语句
                           // 记录卡片真实内容宽度；ScrollArea 内部的 available_width 会被放大，
                           // 这里把子区域宽度钉回真实值，保证"各占一半"等布局按可见宽度计算。
        let content_w = ui.available_width(); // 变量 content_w
        egui::ScrollArea::vertical() // 调用 vertical
            .id_salt("reqbody") // 语句
            .max_height(300.0) // 语句
            .auto_shrink([false, false]) // 语句
            .show(ui, |ui| { // 调用方法 show
                // 语句
                ui.set_width(content_w); // 语句
                match tab.req_subtab { // 模式匹配分支
                    // 分支匹配
                    0 => Self::ui_params(tab, ui),   // 匹配分支
                    1 => Self::ui_auth(tab, ui),     // 匹配分支
                    2 => Self::ui_headers(tab, ui),  // 匹配分支
                    3 => Self::ui_body(tab, ui),     // 匹配分支
                    4 => Self::ui_tests(tab, ui),    // 匹配分支
                    5 => Self::ui_scripts(tab, ui),  // 匹配分支
                    6 => Self::ui_settings(tab, ui), // 匹配分支
                    7 => Self::ui_desc(tab, ui),     // 匹配分支
                    _ => Self::ui_settings(tab, ui), // 匹配分支
                } // 块结束
            }); // 语句
        send // 语句
    } // 块结束
    fn ui_params(tab: &mut Tab, ui: &mut egui::Ui) { // 定义函数 ui_params
        // 函数 ui_params
        ui.label( // 执行语句
            // 语句
            RichText::new( // 执行语句
                "查询参数（URL ? 之后的部分；取消勾选=禁用，发送时不带上但仍保留在集合中）", // 执行语句
            ) // 调用 new
            .color(text_secondary()) // 语句
            .size(11.0), // 语句
        ); // 块结束
        ui.add_space(4.0); // 语句
        let mut changed = false; // 变量 changed
        const ROW_H: f32 = 22.0; // 常量 ROW_H
        const CHECK_W: f32 = 22.0; // 常量 CHECK_W
        const DEL_W: f32 = 26.0; // 常量 DEL_W
                                 // 键、值各占一半：以「启用」勾选框之后的可用宽度二等分，右侧预留「×」按钮。
        ui.horizontal(|ui| { // 执行语句
            // 语句
            ui.add_space(CHECK_W); // 语句
            let rem = (ui.available_width() - DEL_W).max(120.0); // 变量 rem
            let half = ((rem - 8.0) / 2.0).max(60.0); // 变量 half
            ui.add_sized( // 执行语句
                // 语句
                [half, 16.0], // 语句
                egui::Label::new(RichText::new("键").color(text_secondary()).size(11.0)), // 字段 egui
            ); // 块结束
            ui.add_sized( // 执行语句
                // 语句
                [half, 16.0], // 语句
                egui::Label::new(RichText::new("值").color(text_secondary()).size(11.0)), // 字段 egui
            ); // 块结束
        }); // 语句
        ui.add_space(2.0); // 语句
        let mut remove: Option<usize> = None; // 变量 remove
        for i in 0..tab.params.len() { // 遍历循环
            // 循环
            let mut remove_this = false; // 变量 remove_this
            let mut row_changed = false; // 变量 row_changed
            { // 开始代码块
                // 语句
                let r = &mut tab.params[i]; // 变量 r
                ui.horizontal(|ui| { // 执行语句
                    // 语句
                    let mut enabled = !r.disabled; // 变量 enabled
                    if ui.checkbox(&mut enabled, "").changed() { // 条件判断
                        // 条件分支
                        r.disabled = !enabled; // 语句
                        row_changed = true; // 语句
                    } // 块结束
                    let rem = (ui.available_width() - DEL_W).max(120.0); // 变量 rem
                    let half = ((rem - 8.0) / 2.0).max(60.0); // 变量 half
                    if ui // 条件分支
                        .add_sized( // 调用方法 add_sized
                            // 语句
                            [half, ROW_H], // 语句
                            egui::TextEdit::singleline(&mut r.key).hint_text("键"), // 字段 egui
                        ) // 块结束
                        .changed() // 调用方法 changed
                    // 语句
                    { // 开始代码块
                        // 语句
                        row_changed = true; // 语句
                    } // 块结束
                    if ui // 条件分支
                        .add_sized( // 调用方法 add_sized
                            // 语句
                            [half, ROW_H], // 语句
                            egui::TextEdit::singleline(&mut r.value).hint_text("值"), // 字段 egui
                        ) // 块结束
                        .changed() // 调用方法 changed
                    // 语句
                    { // 开始代码块
                        // 语句
                        row_changed = true; // 语句
                    } // 块结束
                    if ui // 条件分支
                        .add( // 调用方法 add
                            // 语句
                            egui::Button::new(RichText::new("×").color(text_secondary())) // 调用 new
                                .frame(false), // 语句
                        ) // 块结束
                        .clicked() // 调用方法 clicked
                    // 语句
                    { // 开始代码块
                        // 语句
                        remove_this = true; // 语句
                    } // 块结束
                }); // 语句
            } // 块结束
            if row_changed { // 条件判断
                // 条件分支
                changed = true; // 语句
            } // 块结束
            if remove_this { // 条件判断
                // 条件分支
                remove = Some(i); // 语句
            } // 块结束
        } // 块结束
        if let Some(i) = remove { // 模式匹配条件分支
            // 条件分支
            tab.params.remove(i); // 语句
            changed = true; // 语句
        } // 块结束
        if ui // 条件分支
            .add( // 调用方法 add
                // 语句
                egui::Button::new(RichText::new("＋ 添加参数").color(brand())) // 调用 new
                    .fill(brand_soft()) // 语句
                    .rounding(Rounding::same(6.0)), // 语句
            ) // 块结束
            .clicked() // 调用方法 clicked
        // 语句
        { // 开始代码块
            // 语句
            tab.params.push(KVRow::default()); // 语句
        } // 块结束
          // 路径变量（:name）
        if !tab.path_rows.is_empty() { // 条件判断
            // 条件分支
            ui.add_space(10.0); // 语句
            ui.label( // 执行语句
                // 语句
                RichText::new("路径变量（URL 中的 :名称；发送时用这里的值替换）") // 调用 new
                    .color(text_secondary()) // 语句
                    .size(11.0), // 语句
            ); // 块结束
            ui.add_space(4.0); // 语句
                               // 名称、值各占一半：占满可用宽度，右侧预留「×」按钮。
            ui.horizontal(|ui| { // 执行语句
                // 语句
                let rem = (ui.available_width() - DEL_W).max(120.0); // 变量 rem
                let half = ((rem - 8.0) / 2.0).max(60.0); // 变量 half
                ui.add_sized( // 执行语句
                    // 语句
                    [half, 16.0], // 语句
                    egui::Label::new(RichText::new("名称").color(text_secondary()).size(11.0)), // 字段 egui
                ); // 块结束
                ui.add_sized( // 执行语句
                    // 语句
                    [half, 16.0], // 语句
                    egui::Label::new(RichText::new("值").color(text_secondary()).size(11.0)), // 字段 egui
                ); // 块结束
            }); // 语句
            ui.add_space(2.0); // 语句
            let mut rmv: Option<usize> = None; // 变量 rmv
            for (i, r) in tab.path_rows.iter_mut().enumerate() { // 遍历循环
                // 循环
                ui.horizontal(|ui| { // 执行语句
                    // 语句
                    let rem = (ui.available_width() - DEL_W).max(120.0); // 变量 rem
                    let half = ((rem - 8.0) / 2.0).max(60.0); // 变量 half
                    ui.add_sized( // 执行语句
                        // 语句
                        [half, ROW_H], // 语句
                        egui::TextEdit::singleline(&mut r.key).hint_text("名称"), // 字段 egui
                    ); // 块结束
                    ui.add_sized( // 执行语句
                        // 语句
                        [half, ROW_H], // 语句
                        egui::TextEdit::singleline(&mut r.value).hint_text("值"), // 字段 egui
                    ); // 块结束
                    if ui // 条件分支
                        .add( // 调用方法 add
                            // 语句
                            egui::Button::new(RichText::new("×").color(text_secondary())) // 调用 new
                                .frame(false), // 语句
                        ) // 块结束
                        .clicked() // 调用方法 clicked
                    // 语句
                    { // 开始代码块
                        // 语句
                        rmv = Some(i); // 语句
                    } // 块结束
                }); // 语句
            } // 块结束
            if let Some(i) = rmv { // 模式匹配条件分支
                // 条件分支
                tab.path_rows.remove(i); // 语句
            } // 块结束
        } // 块结束
          // URL 片段 hash
        ui.add_space(10.0); // 语句
        ui.horizontal(|ui| { // 执行语句
            // 语句
            ui.label( // 执行语句
                RichText::new("URL 片段（#hash）") // 执行语句
                    .color(text_secondary()) // 调用方法 color
                    .size(12.0), // 调用方法 size
            ); // 语句
            if ui // 条件分支
                .add( // 调用方法 add
                    // 语句
                    egui::TextEdit::singleline(&mut tab.hash) // 调用 singleline
                        .desired_width(240.0) // 语句
                        .hint_text("锚点/片段，可留空"), // 语句
                ) // 块结束
                .changed() // 调用方法 changed
            // 语句
            { // 开始代码块
                // 语句
                changed = true; // 语句
            } // 块结束
        }); // 语句
        if changed { // 条件判断
            // 条件分支
            rebuild_url(tab); // 调用 rebuild_url
        } // 块结束
    } // 块结束
    fn ui_auth(tab: &mut Tab, ui: &mut egui::Ui) { // 定义函数 ui_auth
        // 函数 ui_auth
        ui.horizontal(|ui| { // 执行语句
            // 语句
            ui.label(RichText::new("授权类型").color(text_secondary()).size(12.0)); // 语句
            let cur = match tab.auth_kind.as_str() { // 绑定变量 cur
                // 变量 cur
                "bearer" => "Bearer 令牌",     // 匹配分支
                "basic" => "基本认证",         // 匹配分支
                "apikey" => "API 密钥",        // 匹配分支
                "oauth2" => "OAuth 2.0",       // 匹配分支
                "oauth1" => "OAuth 1.0",       // 匹配分支
                "awsv4" => "AWS 签名 (SigV4)", // 匹配分支
                "jwt" => "JWT Bearer",         // 匹配分支
                "digest" => "Digest 摘要认证", // 匹配分支
                "ntlm" => "NTLM（不支持）",    // 匹配分支
                _ => "无",                     // 匹配分支
            }; // 块结束
            egui::ComboBox::from_id_salt("auth_kind") // 调用 from_id_salt
                .selected_text(cur) // 语句
                .show_ui(ui, |ui| { // 调用方法 show_ui
                    // 语句
                    ui.selectable_value(&mut tab.auth_kind, "none".into(), "无"); // 语句
                    ui.selectable_value(&mut tab.auth_kind, "bearer".into(), "Bearer 令牌"); // 语句
                    ui.selectable_value(&mut tab.auth_kind, "basic".into(), "基本认证"); // 语句
                    ui.selectable_value(&mut tab.auth_kind, "apikey".into(), "API 密钥"); // 语句
                    ui.selectable_value(&mut tab.auth_kind, "oauth2".into(), "OAuth 2.0"); // 语句
                    ui.selectable_value(&mut tab.auth_kind, "oauth1".into(), "OAuth 1.0"); // 语句
                    ui.selectable_value(&mut tab.auth_kind, "awsv4".into(), "AWS 签名 (SigV4)"); // 语句
                    ui.selectable_value(&mut tab.auth_kind, "jwt".into(), "JWT Bearer"); // 语句
                    ui.selectable_value(&mut tab.auth_kind, "digest".into(), "Digest 摘要认证"); // 语句
                    ui.selectable_value(&mut tab.auth_kind, "ntlm".into(), "NTLM（不支持）"); // 执行语句
                    // 语句
                }); // 语句
        }); // 语句
        ui.add_space(6.0); // 语句
        match tab.auth_kind.as_str() { // 模式匹配分支
            // 分支匹配
            "bearer" => { // 匹配分支处理
                // 匹配分支
                ui.label(RichText::new("令牌").color(text_secondary()).size(12.0)); // 语句
                ui.add( // 执行语句
                    // 语句
                    egui::TextEdit::singleline(&mut tab.auth_token) // 调用 singleline
                        .desired_width(f32::INFINITY) // 语句
                        .hint_text("粘贴 Bearer 令牌"), // 语句
                ); // 块结束
                ui.label( // 执行语句
                    // 语句
                    RichText::new("发送时会添加请求头：Authorization: Bearer <令牌>") // 调用 new
                        .color(text_secondary()) // 语句
                        .size(11.0), // 语句
                ); // 块结束
            } // 块结束
            "basic" => { // 匹配分支处理
                // 匹配分支
                ui.horizontal(|ui| { // 执行语句
                    // 语句
                    ui.label(RichText::new("用户名").color(text_secondary()).size(12.0)); // 语句
                    ui.add(egui::TextEdit::singleline(&mut tab.auth_user).desired_width(200.0)); // 执行语句
                    // 语句
                }); // 语句
                ui.horizontal(|ui| { // 执行语句
                    // 语句
                    ui.label(RichText::new("密码").color(text_secondary()).size(12.0)); // 语句
                    ui.add( // 执行语句
                        // 语句
                        egui::TextEdit::singleline(&mut tab.auth_pass) // 调用 singleline
                            .desired_width(200.0) // 语句
                            .password(true), // 语句
                    ); // 块结束
                }); // 语句
            } // 块结束
            "apikey" => { // 匹配分支处理
                // 匹配分支
                ui.horizontal(|ui| { // 执行语句
                    // 语句
                    ui.label( // 执行语句
                        RichText::new("请求头名称") // 执行语句
                            .color(text_secondary()) // 调用方法 color
                            .size(12.0), // 调用方法 size
                    ); // 语句
                    ui.add( // 执行语句
                        // 语句
                        egui::TextEdit::singleline(&mut tab.auth_key) // 调用 singleline
                            .desired_width(200.0) // 语句
                            .hint_text("X-API-Key"), // 语句
                    ); // 块结束
                }); // 语句
                ui.horizontal(|ui| { // 执行语句
                    // 语句
                    ui.label(RichText::new("值").color(text_secondary()).size(12.0)); // 语句
                    ui.add(egui::TextEdit::singleline(&mut tab.auth_value).desired_width(260.0)); // 执行语句
                    // 语句
                }); // 语句
            } // 块结束
            "oauth2" => { // 匹配分支处理
                // 匹配分支
                let grant = tab // 变量 grant
                    .oauth2 // 语句
                    .get("grant_type") // 语句
                    .cloned() // 语句
                    .unwrap_or_else(|| "client_credentials".into()); // 语句
                ui.horizontal(|ui| { // 执行语句
                    // 语句
                    ui.label(RichText::new("授权流程").color(text_secondary()).size(12.0)); // 语句
                    egui::ComboBox::from_id_salt("oauth2_grant") // 调用 from_id_salt
                        .selected_text(grant_label(&grant)) // 语句
                        .show_ui(ui, |ui| { // 调用方法 show_ui
                            // 语句
                            for g in ["client_credentials", "password", "refresh_token"] { // 遍历循环
                                // 循环
                                let slot = tab // 变量 slot
                                    .oauth2 // 语句
                                    .entry("grant_type".to_string()) // 语句
                                    .or_insert_with(|| g.to_string()); // 语句
                                ui.selectable_value(slot, g.to_string(), grant_label(g)); // 执行语句
                                // 语句
                            } // 块结束
                        }); // 语句
                }); // 语句
                ui.add_space(4.0); // 语句
                oauth2_field( // 调用 oauth2_field
                    ui, // 传入或列举 ui
                    &mut tab.oauth2, // 执行语句
                    "令牌地址 (accessTokenUrl)", // 执行语句
                    "accessTokenUrl", // 执行语句
                    false, // 布尔常量值
                ); // 调用 oauth2_field
                oauth2_field(ui, &mut tab.oauth2, "client_id", "client_id", false); // 调用 oauth2_field
                oauth2_field(ui, &mut tab.oauth2, "client_secret", "client_secret", true); // 调用 oauth2_field
                oauth2_field(ui, &mut tab.oauth2, "scope", "scope", false); // 调用 oauth2_field
                if grant == "password" { // 条件判断
                    // 条件分支
                    oauth2_field(ui, &mut tab.oauth2, "用户名", "username", false); // 调用 oauth2_field
                    oauth2_field(ui, &mut tab.oauth2, "密码", "password", true); // 调用 oauth2_field
                    // 调用 oauth2_field
                } // 块结束
                if grant == "refresh_token" { // 条件判断
                    // 条件分支
                    oauth2_field(ui, &mut tab.oauth2, "refresh_token", "refresh_token", true); // 调用 oauth2_field
                    // 调用 oauth2_field
                } // 块结束
                oauth2_field( // 调用 oauth2_field
                    ui, // 传入或列举 ui
                    &mut tab.oauth2, // 执行语句
                    "访问令牌 (可选，填了直接使用)", // 执行语句
                    "accessToken", // 执行语句
                    true, // 布尔常量值
                ); // 调用 oauth2_field
                ui.label( // 语句
                    RichText::new("发送时会向令牌地址请求访问令牌，并添加响应头 Authorization: Bearer <token>") // 调用 new
                        .color(text_secondary()) // 语句
                        .size(11.0), // 语句
                ); // 块结束
            } // 块结束
            "oauth1" | "awsv4" | "jwt" | "digest" | "ntlm" => { // 匹配分支处理
                // 匹配分支
                if tab.auth_extra.is_empty() { // 条件判断
                    // 条件分支
                    for k in default_auth_keys(&tab.auth_kind) { // 遍历循环
                        // 循环
                        tab.auth_extra.push(KVRow { // 执行语句
                            // 语句
                            key: k.to_string(),   // 字段 key
                            ..Default::default()  // 语句
                        }); // 语句
                    } // 块结束
                } // 块结束
                if tab.auth_kind == "ntlm" { // 条件判断
                    // 条件分支
                    ui.label( // 执行语句
                        // 语句
                        RichText::new("NTLM 握手协议较复杂，暂未实现；请改用 Basic / Bearer。") // 调用 new
                            .color(Color32::from_rgb(235, 32, 19)) // 语句
                            .size(11.0), // 语句
                    ); // 块结束
                } // 块结束
                  // 键、值各占一半，填满可用宽度。
                ui.horizontal(|ui| { // 执行语句
                    // 语句
                    let half = ((ui.available_width() - 8.0) / 2.0).max(60.0); // 变量 half
                    ui.add_sized( // 执行语句
                        // 语句
                        [half, 16.0], // 语句
                        egui::Label::new(RichText::new("键").color(text_secondary()).size(11.0)), // 字段 egui
                    ); // 块结束
                    ui.add_sized( // 执行语句
                        // 语句
                        [half, 16.0], // 语句
                        egui::Label::new(RichText::new("值").color(text_secondary()).size(11.0)), // 字段 egui
                    ); // 块结束
                }); // 语句
                ui.add_space(2.0); // 语句
                for r in tab.auth_extra.iter_mut() { // 遍历循环
                    // 循环
                    ui.horizontal(|ui| { // 执行语句
                        // 语句
                        let half = ((ui.available_width() - 8.0) / 2.0).max(60.0); // 变量 half
                        ui.add_sized( // 执行语句
                            // 语句
                            [half, 22.0], // 语句
                            egui::TextEdit::singleline(&mut r.key).hint_text("键"), // 字段 egui
                        ); // 块结束
                        ui.add_sized( // 执行语句
                            // 语句
                            [half, 22.0], // 语句
                            egui::TextEdit::singleline(&mut r.value).hint_text("值"), // 字段 egui
                        ); // 块结束
                    }); // 语句
                } // 块结束
            } // 块结束
            _ => { // 匹配分支处理
                // 匹配分支
                ui.label(RichText::new("此请求不使用授权。").color(text_secondary())); // 执行语句
                // 语句
            } // 块结束
        } // 块结束
    } // 块结束
    fn ui_headers(tab: &mut Tab, ui: &mut egui::Ui) { // 定义函数 ui_headers
        // 函数 ui_headers
        // 请求头以「键/值输入框」呈现（含默认请求头），不使用“启用”勾选框。
        // 键、值各占一半：用 ui.columns(2) 在「×按钮之前」的剩余区域内强制二等分。
        const ROW_H: f32 = 22.0; // 常量 ROW_H
        const RESERVE_DEL: f32 = 26.0; // 预留给右侧「×」按钮
                                       // 表头
        ui.horizontal(|ui| { // 执行语句
            // 语句
            let rem = (ui.available_width() - RESERVE_DEL).max(120.0); // 变量 rem
            ui.allocate_ui_with_layout( // 执行语句
                // 语句
                egui::vec2(rem, 16.0),                            // 字段 egui
                egui::Layout::left_to_right(egui::Align::Center), // 字段 egui
                |ui| { // 执行语句
                    // 语句
                    ui.columns(2, |cols| { // 执行语句
                        // 语句
                        let w0 = cols[0].available_width(); // 变量 w0
                        cols[0].add_sized( // 执行语句
                            // 语句
                            [w0, 16.0], // 语句
                            egui::Label::new( // 字段/参数 egui
                                // 调用 new
                                RichText::new("键").color(text_secondary()).size(11.0), // 字段 RichText
                            ), // 语句
                        ); // 块结束
                        let w1 = cols[1].available_width(); // 变量 w1
                        cols[1].add_sized( // 执行语句
                            // 语句
                            [w1, 16.0], // 语句
                            egui::Label::new( // 字段/参数 egui
                                // 调用 new
                                RichText::new("值").color(text_secondary()).size(11.0), // 字段 RichText
                            ), // 语句
                        ); // 块结束
                    }); // 语句
                }, // 块结束
            ); // 块结束
        }); // 语句
        ui.add_space(2.0); // 语句
        let mut remove: Option<usize> = None; // 变量 remove
        for i in 0..tab.headers.len() { // 遍历循环
            // 循环
            { // 开始代码块
                // 语句
                let h = &mut tab.headers[i]; // 变量 h
                let key = &mut h.key; // 变量 key
                let value = &mut h.value; // 变量 value
                ui.horizontal(|ui| { // 执行语句
                    // 语句
                    let rem = (ui.available_width() - RESERVE_DEL).max(120.0); // 变量 rem
                    ui.allocate_ui_with_layout( // 执行语句
                        // 语句
                        egui::vec2(rem, ROW_H), // 字段 egui
                        egui::Layout::left_to_right(egui::Align::Center), // 字段 egui
                        |ui| { // 执行语句
                            // 语句
                            ui.columns(2, |cols| { // 执行语句
                                // 语句
                                let w0 = cols[0].available_width(); // 变量 w0
                                cols[0].add_sized( // 执行语句
                                    // 语句
                                    [w0, ROW_H], // 语句
                                    egui::TextEdit::singleline(key).hint_text("请求头名"), // 字段 egui
                                ); // 块结束
                                let w1 = cols[1].available_width(); // 变量 w1
                                cols[1].add_sized( // 执行语句
                                    // 语句
                                    [w1, ROW_H], // 语句
                                    egui::TextEdit::singleline(value).hint_text("值"), // 字段 egui
                                ); // 块结束
                            }); // 语句
                        }, // 块结束
                    ); // 块结束
                    if ui // 条件分支
                        .add( // 调用方法 add
                            // 语句
                            egui::Button::new(RichText::new("×").color(text_secondary())) // 调用 new
                                .frame(false), // 语句
                        ) // 块结束
                        .clicked() // 调用方法 clicked
                    // 语句
                    { // 开始代码块
                        // 语句
                        remove = Some(i); // 语句
                    } // 块结束
                }); // 语句
            } // 块结束
        } // 块结束
        if let Some(i) = remove { // 模式匹配条件分支
            // 条件分支
            tab.headers.remove(i); // 语句
        } // 块结束
        if ui // 条件分支
            .add( // 调用方法 add
                // 语句
                egui::Button::new(RichText::new("＋ 添加请求头").color(brand())) // 调用 new
                    .fill(brand_soft()) // 语句
                    .rounding(Rounding::same(6.0)), // 语句
            ) // 块结束
            .clicked() // 调用方法 clicked
        // 语句
        { // 开始代码块
            // 语句
            tab.headers.push(HeaderRow::default()); // 语句
        } // 块结束
    } // 块结束
    fn ui_body(tab: &mut Tab, ui: &mut egui::Ui) { // 定义函数 ui_body
        // 函数 ui_body
        // 类型选择行（对齐 Postman：none / form-data / x-www-form-urlencoded / raw / binary / GraphQL）
        ui.horizontal(|ui| { // 执行语句
            // 语句
            ui.label(RichText::new("类型").color(text_secondary()).size(12.0)); // 语句
            egui::ComboBox::from_id_salt("bodytype") // 调用 from_id_salt
                .width(210.0) // 语句
                .selected_text(body_type_label(&tab.body_type)) // 语句
                .show_ui(ui, |ui| { // 调用方法 show_ui
                    // 语句
                    for t in [ // 遍历循环
                        // 循环
                        "none",                  // 语句
                        "form-data",             // 语句
                        "x-www-form-urlencoded", // 语句
                        "raw",                   // 语句
                        "binary",                // 语句
                        "graphql",               // 语句
                    ] { // 执行语句
                        // 语句
                        ui.selectable_value(&mut tab.body_type, t.to_string(), body_type_label(t)); // 执行语句
                        // 语句
                    } // 块结束
                }); // 语句
            if tab.body_type == "raw" { // 条件判断
                // 条件分支
                ui.add_space(10.0); // 语句
                ui.label(RichText::new("语言").color(text_secondary()).size(12.0)); // 语句
                egui::ComboBox::from_id_salt("rawlang") // 调用 from_id_salt
                    .width(120.0) // 语句
                    .selected_text(&tab.raw_lang) // 语句
                    .show_ui(ui, |ui| { // 调用方法 show_ui
                        // 语句
                        for l in ["Text", "JSON", "XML", "HTML", "JavaScript"] { // 遍历循环
                            // 循环
                            ui.selectable_value(&mut tab.raw_lang, l.to_string(), l); // 执行语句
                            // 语句
                        } // 块结束
                    }); // 语句
                if tab.raw_lang == "JSON" && !tab.body.trim().is_empty() { // 条件判断
                    // 条件分支
                    if ui // 条件分支
                        .add( // 调用方法 add
                            // 语句
                            egui::Button::new(RichText::new("格式化").color(brand())) // 调用 new
                                .fill(brand_soft()) // 语句
                                .rounding(Rounding::same(6.0)), // 语句
                        ) // 块结束
                        .clicked() // 调用方法 clicked
                    // 语句
                    { // 开始代码块
                        // 语句
                        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&tab.body) { // 模式匹配条件分支
                            // 条件分支
                            if let Ok(p) = serde_json::to_string_pretty(&v) { // 模式匹配条件分支
                                // 条件分支
                                tab.body = p; // 语句
                            } // 块结束
                        } // 块结束
                    } // 块结束
                } // 块结束
            } // 块结束
        }); // 语句
        ui.add_space(8.0); // 语句
        match tab.body_type.as_str() { // 模式匹配分支
            // 分支匹配
            "none" => { // 匹配分支处理
                // 匹配分支
                ui.label( // 执行语句
                    // 语句
                    RichText::new( // 执行语句
                        // 调用 new
                        "该请求没有请求体。可在上方「类型」中选择 raw / 表单 / 二进制 / GraphQL。", // 语句
                    ) // 块结束
                    .color(text_secondary()) // 语句
                    .size(12.0), // 语句
                ); // 块结束
            } // 块结束
            "raw" => { // 匹配分支处理
                // 匹配分支
                ui.add( // 执行语句
                    // 语句
                    egui::TextEdit::multiline(&mut tab.body) // 调用 multiline
                        .code_editor() // 语句
                        .desired_rows(12) // 语句
                        .desired_width(f32::INFINITY) // 语句
                        .hint_text(if tab.raw_lang == "JSON" { // 调用方法 hint_text
                            // 语句
                            "{\n  \"键\": \"值\"\n}" // 语句
                        } else { // 否则分支
                            // 语句
                            "请求体内容…" // 语句
                        }), // 语句
                ); // 块结束
            } // 块结束
            "x-www-form-urlencoded" => { // 匹配分支处理
                // 匹配分支
                Self::ui_kv_editor(ui, &mut tab.url_rows, false, "urlenc"); // 调用 ui_kv_editor
            } // 块结束
            "form-data" => { // 匹配分支处理
                // 匹配分支
                Self::ui_kv_editor(ui, &mut tab.form_rows, true, "formdata"); // 调用 ui_kv_editor
            } // 块结束
            "binary" => { // 匹配分支处理
                // 匹配分支
                ui.label( // 执行语句
                    // 语句
                    RichText::new("选择一个本地文件作为原始请求体（binary）。") // 调用 new
                        .color(text_secondary()) // 语句
                        .size(12.0), // 语句
                ); // 块结束
                ui.add_space(4.0); // 语句
                ui.horizontal(|ui| { // 执行语句
                    // 语句
                    ui.label(RichText::new("文件路径").color(text_secondary()).size(12.0)); // 语句
                    ui.add( // 语句
                        egui::TextEdit::singleline(&mut tab.file_path) // 调用 singleline
                            .desired_width(f32::INFINITY) // 语句
                            .hint_text("C:\\path\\to\\file.bin（留空则不发送请求体）"), // 语句
                    ); // 块结束
                }); // 语句
            } // 块结束
            "graphql" => { // 匹配分支处理
                // 匹配分支
                ui.label( // 执行语句
                    RichText::new("查询（Query）") // 执行语句
                        .color(text_secondary()) // 调用方法 color
                        .size(12.0), // 调用方法 size
                ); // 语句
                ui.add( // 执行语句
                    // 语句
                    egui::TextEdit::multiline(&mut tab.gql_query) // 调用 multiline
                        .code_editor() // 语句
                        .desired_rows(8) // 语句
                        .desired_width(f32::INFINITY) // 语句
                        .hint_text("query {\n  ...\n}"), // 语句
                ); // 块结束
                ui.add_space(6.0); // 语句
                ui.label( // 执行语句
                    // 语句
                    RichText::new("变量（Variables，JSON）") // 调用 new
                        .color(text_secondary()) // 语句
                        .size(12.0), // 语句
                ); // 块结束
                ui.add( // 执行语句
                    // 语句
                    egui::TextEdit::multiline(&mut tab.gql_vars) // 调用 multiline
                        .code_editor() // 语句
                        .desired_rows(5) // 语句
                        .desired_width(f32::INFINITY) // 语句
                        .hint_text("{\n  \"变量\": \"值\"\n}"), // 语句
                ); // 块结束
            } // 块结束
            _ => {} // 匹配分支
        } // 块结束
    } // 块结束
    /// 表单类请求体编辑器（urlencoded / form-data 通用）。
    fn ui_kv_editor( // 定义函数 ui_kv_editor
        // 函数 ui_kv_editor
        ui: &mut egui::Ui,     // 字段 ui
        rows: &mut Vec<KVRow>, // 字段 rows
        allow_file: bool,      // 字段 allow_file
        id: &str,              // 字段 id
    ) { // 执行语句
        // 语句
        const ROW_H: f32 = 22.0; // 常量 ROW_H
        const CHECK_W: f32 = 22.0; // 常量 CHECK_W
        const DEL_W: f32 = 26.0; // 常量 DEL_W
        let reserved = DEL_W + if allow_file { 84.0 } else { 0.0 }; // 变量 reserved
                                                                    // 键、值各占一半：勾选框之后、类型/删除之前，剩余宽度二等分并填满。
        ui.horizontal(|ui| { // 执行语句
            // 语句
            ui.add_space(CHECK_W); // 语句
            let rem = (ui.available_width() - reserved).max(160.0); // 变量 rem
            let half = ((rem - 8.0) / 2.0).max(60.0); // 变量 half
            ui.add_sized( // 执行语句
                // 语句
                [half, 16.0], // 语句
                egui::Label::new(RichText::new("键").color(text_secondary()).size(11.0)), // 字段 egui
            ); // 块结束
            ui.add_sized( // 执行语句
                // 语句
                [half, 16.0], // 语句
                egui::Label::new(RichText::new("值").color(text_secondary()).size(11.0)), // 字段 egui
            ); // 块结束
        }); // 语句
        ui.add_space(2.0); // 语句
        let mut remove: Option<usize> = None; // 变量 remove
        for (i, r) in rows.iter_mut().enumerate() { // 遍历循环
            // 循环
            ui.horizontal(|ui| { // 执行语句
                // 语句
                let mut enabled = !r.disabled; // 变量 enabled
                if ui.checkbox(&mut enabled, "").changed() { // 条件判断
                    // 条件分支
                    r.disabled = !enabled; // 语句
                } // 块结束
                let rem = (ui.available_width() - reserved).max(160.0); // 变量 rem
                let half = ((rem - 8.0) / 2.0).max(60.0); // 变量 half
                ui.add_sized( // 执行语句
                    // 语句
                    [half, ROW_H],                                          // 语句
                    egui::TextEdit::singleline(&mut r.key).hint_text("键"), // 字段 egui
                ); // 块结束
                let hint = if allow_file && r.is_file { // 绑定变量 hint
                    // 变量 hint
                    "文件路径" // 语句
                } else { // 否则分支
                    // 语句
                    "值" // 语句
                }; // 块结束
                ui.add_sized( // 执行语句
                    // 语句
                    [half, ROW_H],                                            // 语句
                    egui::TextEdit::singleline(&mut r.value).hint_text(hint), // 字段 egui
                ); // 块结束
                if allow_file { // 条件判断
                    // 条件分支
                    let mut is_file = r.is_file; // 变量 is_file
                    egui::ComboBox::from_id_salt(format!("kvtype_{}_{}", id, i)) // 调用 from_id_salt
                        .width(72.0) // 语句
                        .selected_text(if is_file { "文件" } else { "文本" }) // 语句
                        .show_ui(ui, |ui| { // 调用方法 show_ui
                            // 语句
                            ui.selectable_value(&mut is_file, false, "文本"); // 语句
                            ui.selectable_value(&mut is_file, true, "文件"); // 语句
                        }); // 语句
                    r.is_file = is_file; // 语句
                } // 块结束
                if ui // 条件分支
                    .add( // 调用方法 add
                        // 语句
                        egui::Button::new(RichText::new("×").color(text_secondary())) // 调用 new
                            .frame(false), // 语句
                    ) // 块结束
                    .clicked() // 调用方法 clicked
                // 语句
                { // 开始代码块
                    // 语句
                    remove = Some(i); // 语句
                } // 块结束
            }); // 语句
        } // 块结束
        if let Some(i) = remove { // 模式匹配条件分支
            // 条件分支
            rows.remove(i); // 语句
        } // 块结束
        if ui // 条件分支
            .add( // 调用方法 add
                // 语句
                egui::Button::new(RichText::new("＋ 添加一行").color(brand())) // 调用 new
                    .fill(brand_soft()) // 语句
                    .rounding(Rounding::same(6.0)), // 语句
            ) // 块结束
            .clicked() // 调用方法 clicked
        // 语句
        { // 开始代码块
            // 语句
            rows.push(KVRow::default()); // 语句
        } // 块结束
    } // 块结束
    fn ui_tests(tab: &mut Tab, ui: &mut egui::Ui) { // 定义函数 ui_tests
        // 函数 ui_tests
        ui.label( // 语句
            RichText::new( // 调用 new
                "测试断言（JSON 数组）。支持 type：status_equals / body_contains / json_path_exists / body_equals / response_time / regex 等。发送后可在响应区「测试」查看结果。", // 语句
            ) // 块结束
            .color(text_secondary()) // 语句
            .size(11.0), // 语句
        ); // 块结束
        ui.add_space(4.0); // 语句
        ui.add( // 执行语句
            // 语句
            egui::TextEdit::multiline(&mut tab.tests_text) // 调用 multiline
                .code_editor() // 语句
                .desired_rows(10) // 语句
                .desired_width(f32::INFINITY) // 语句
                .hint_text("[\n  { \"type\": \"status_equals\", \"value\": 200 }\n]"), // 语句
        ); // 块结束
        if tab.tests_text.trim().is_empty() { // 条件判断
            // 条件分支
            tab.tests.clear(); // 语句
            ui.label( // 执行语句
                RichText::new("当前无测试断言") // 执行语句
                    .color(text_secondary()) // 调用方法 color
                    .size(11.0), // 调用方法 size
            ); // 语句
        } else { // 否则分支
            // 语句
            match serde_json::from_str::<Vec<TestAssertion>>(&tab.tests_text) { // 模式匹配分支
                // 分支匹配
                Ok(v) => { // 返回成功结果
                    // 匹配分支
                    let n = v.len(); // 变量 n
                    tab.tests = v; // 语句
                    ui.label( // 执行语句
                        // 语句
                        RichText::new(format!("已解析 {} 条断言", n)) // 调用 new
                            .color(Color32::from_rgb(73, 162, 91)) // 语句
                            .size(11.0), // 语句
                    ); // 块结束
                } // 块结束
                Err(e) => { // 返回错误结果
                    // 匹配分支
                    ui.label( // 执行语句
                        // 语句
                        RichText::new(format!("JSON 解析错误：{}", e)) // 调用 new
                            .color(Color32::from_rgb(235, 32, 19)) // 语句
                            .size(11.0), // 语句
                    ); // 块结束
                } // 块结束
            } // 块结束
        } // 块结束
    } // 块结束
    fn ui_scripts(tab: &mut Tab, ui: &mut egui::Ui) { // 定义函数 ui_scripts
        // 函数 ui_scripts
        ui.label( // 语句
            RichText::new( // 调用 new
                "前置脚本：请求发送前执行，可用 pm.environment.set / pm.globals.set / pm.collectionVariables.set / pm.variables.set 写入变量。", // 语句
            ) // 块结束
            .color(text_secondary()) // 语句
            .size(11.0), // 语句
        ); // 块结束
        ui.add( // 执行语句
            // 语句
            egui::TextEdit::multiline(&mut tab.pre_script) // 调用 multiline
                .code_editor() // 语句
                .desired_rows(7) // 语句
                .desired_width(f32::INFINITY) // 语句
                .hint_text("pm.environment.set(\"token\", \"abc123\");"), // 语句
        ); // 块结束
        ui.add_space(8.0); // 语句
        ui.label( // 语句
            RichText::new( // 调用 new
                "测试脚本：响应返回后执行。支持 pm.test(name, function(){ ... })、pm.response.to.have.status(N)、pm.expect(pm.response.code).to.eql(N)、pm.expect(pm.response.json().a.b).to.eql(\"x\")。结果会显示在响应区「测试」。", // 语句
            ) // 块结束
            .color(text_secondary()) // 语句
            .size(11.0), // 语句
        ); // 块结束
        ui.add( // 语句
            egui::TextEdit::multiline(&mut tab.test_script) // 调用 multiline
                .code_editor() // 语句
                .desired_rows(8) // 语句
                .desired_width(f32::INFINITY) // 语句
                .hint_text( // 语句
                    "pm.test(\"状态为 200\", function () {\n    pm.response.to.have.status(200);\n});", // 语句
                ), // 语句
        ); // 块结束
    } // 块结束
    fn ui_settings(tab: &mut Tab, ui: &mut egui::Ui) { // 定义函数 ui_settings
        // 函数 ui_settings
        ui.label( // 语句
            RichText::new( // 调用 new
                "请求级网络设置：留空的项使用全局配置（全局可用环境变量 PMRS_PROXY / PMRS_INSECURE / PMRS_CONNECT_TIMEOUT / PMRS_MAX_REDIRECTS / PMRS_CA_BUNDLE / PMRS_CLIENT_CERT / PMRS_CLIENT_KEY 设置）。", // 语句
            ) // 块结束
            .color(text_secondary()) // 语句
            .size(11.0), // 语句
        ); // 块结束
        ui.add_space(6.0); // 语句
        ui.horizontal(|ui| { // 执行语句
            // 语句
            ui.label( // 执行语句
                RichText::new("超时（秒）") // 执行语句
                    .color(text_secondary()) // 调用方法 color
                    .size(12.0), // 调用方法 size
            ); // 语句
            ui.add( // 执行语句
                // 语句
                egui::TextEdit::singleline(&mut tab.req_timeout) // 调用 singleline
                    .desired_width(80.0) // 语句
                    .hint_text("全局"), // 语句
            ); // 块结束
            ui.add_space(12.0); // 语句
            ui.checkbox( // 执行语句
                // 语句
                &mut tab.follow_redirects,                           // 语句
                RichText::new("跟随重定向").color(text_secondary()), // 字段 RichText
            ); // 块结束
            ui.add_space(12.0); // 语句
            ui.checkbox( // 执行语句
                // 语句
                &mut tab.insecure, // 语句
                RichText::new("跳过 TLS 证书校验（不安全）").color(text_secondary()), // 字段 RichText
            ); // 块结束
        }); // 语句
        ui.add_space(6.0); // 语句
        ui.horizontal(|ui| { // 执行语句
            // 语句
            ui.add_sized( // 执行语句
                // 语句
                [90.0, 20.0], // 语句
                egui::Label::new(RichText::new("代理").color(text_secondary()).size(12.0)), // 字段 egui
            ); // 块结束
            ui.add( // 语句
                egui::TextEdit::singleline(&mut tab.proxy) // 调用 singleline
                    .desired_width(f32::INFINITY) // 语句
                    .hint_text("http://127.0.0.1:8080（SOCKS 需启用 reqwest 的 socks 特性）"), // 语句
            ); // 块结束
        }); // 语句
        ui.horizontal(|ui| { // 执行语句
            // 语句
            ui.add_sized( // 执行语句
                // 语句
                [90.0, 20.0], // 语句
                egui::Label::new( // 字段/参数 egui
                    RichText::new("客户端证书") // 执行语句
                        .color(text_secondary()) // 调用方法 color
                        .size(12.0), // 调用方法 size
                ), // 字段 egui
            ); // 块结束
            ui.add( // 执行语句
                // 语句
                egui::TextEdit::singleline(&mut tab.client_cert) // 调用 singleline
                    .desired_width(f32::INFINITY) // 语句
                    .hint_text("client.crt / PEM 路径"), // 语句
            ); // 块结束
        }); // 语句
        ui.horizontal(|ui| { // 执行语句
            // 语句
            ui.add_sized( // 执行语句
                // 语句
                [90.0, 20.0], // 语句
                egui::Label::new( // 字段/参数 egui
                    RichText::new("客户端私钥") // 执行语句
                        .color(text_secondary()) // 调用方法 color
                        .size(12.0), // 调用方法 size
                ), // 字段 egui
            ); // 块结束
            ui.add( // 执行语句
                // 语句
                egui::TextEdit::singleline(&mut tab.client_key) // 调用 singleline
                    .desired_width(f32::INFINITY) // 语句
                    .hint_text("client.key / PEM 路径"), // 语句
            ); // 块结束
        }); // 语句
    } // 块结束
    fn ui_desc(tab: &mut Tab, ui: &mut egui::Ui) { // 定义函数 ui_desc
        // 函数 ui_desc
        ui.label( // 语句
            RichText::new("请求描述（保存到集合后写入 item.description，供文档/团队查看；支持 Markdown 文本）") // 调用 new
                .color(text_secondary()) // 语句
                .size(11.0), // 语句
        ); // 块结束
        ui.add_space(6.0); // 语句
        ui.add( // 执行语句
            // 语句
            egui::TextEdit::multiline(&mut tab.description) // 调用 multiline
                .desired_width(f32::INFINITY) // 语句
                .desired_rows(8) // 语句
                .hint_text("例如：创建用户，需 Bearer 令牌；返回 201 与用户 ID。"), // 语句
        ); // 块结束
        if ui.button("从响应体填入").clicked() { // 条件判断
            // 条件分支
            if let Some(r) = &tab.response { // 模式匹配条件分支
                // 条件分支
                tab.description = r.body.clone(); // 语句
            } // 块结束
        } // 块结束
    } // 块结束

} // 结束代码块
