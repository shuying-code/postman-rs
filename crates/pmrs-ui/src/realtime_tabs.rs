//! Tools & realtime workbench panel: WebSocket, import/export, runner, codegen, Cookie manager.（中文说明：端口）
use crate::state::*; // 引入模块 crate::state::*
use crate::theme::*; // 引入模块 crate::theme::*
use egui::{Color32, RichText, Rounding}; // 引入模块 egui::
use std::sync::atomic::Ordering; // 引入模块 std::sync::atomic::Ordering

impl GuiApp { // 实现方法或特征
    pub(crate) fn ui_side_tools(&mut self, ui: &mut egui::Ui) { // 定义公开函数 ui_side_tools
        // 函数 ui_side_tools
        egui::ScrollArea::vertical() // 调用 vertical
            .id_salt("tools") // 语句
            .auto_shrink([false, false]) // 语句
            .show(ui, |ui| { // 调用方法 show
                // 语句
                // 外观 / 主题
                section_title(ui, "外观 / 主题"); // 调用 section_title
                ui.horizontal_wrapped(|ui| { // 执行语句
                    // 语句
                    let mut sel = self.theme; // 变量 sel
                    egui::ComboBox::from_id_salt("tools_theme") // 调用 from_id_salt
                        .width(150.0) // 语句
                        .selected_text(THEMES[sel.min(THEMES.len() - 1)].name) // 语句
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
                        apply_theme(ui.ctx(), sel); // 调用 apply_theme
                        self.push_action(GuiAction::SaveTheme(sel)); // 调用 save_theme
                    } // 块结束
                    let mut follow = self.follow_system; // 变量 follow
                    if ui // 条件分支
                        .checkbox( // 调用方法 checkbox
                            // 语句
                            &mut follow,                                       // 语句
                            RichText::new("跟随系统").color(text_secondary()), // 字段 RichText
                        ) // 块结束
                        .changed() // 调用方法 changed
                    // 语句
                    { // 开始代码块
                        // 语句
                        self.follow_system = follow; // 语句
                        FOLLOW_SYSTEM.store(follow, Ordering::Relaxed); // 语句
                    } // 块结束
                }); // 语句
                ui.horizontal_wrapped(|ui| { // 执行语句
                    // 语句
                    ui.label(RichText::new("强调色 #").color(text_secondary()).size(12.0)); // 语句
                    ui.add( // 执行语句
                        // 语句
                        egui::TextEdit::singleline(&mut self.accent_hex) // 调用 singleline
                            .desired_width(90.0) // 语句
                            .hint_text("FF6C37"), // 语句
                    ); // 块结束
                    if ui // 条件分支
                        .add( // 调用方法 add
                            // 语句
                            egui::Button::new( // 字段/参数 egui
                                // 调用 new
                                RichText::new("应用强调色").color(Color32::WHITE).strong(), // 字段 RichText
                            ) // 块结束
                            .fill(brand()) // 语句
                            .rounding(Rounding::same(6.0)), // 语句
                        ) // 块结束
                        .clicked() // 调用方法 clicked
                    // 语句
                    { // 开始代码块
                        // 语句
                        if let Some(rgbv) = parse_hex_color(&self.accent_hex) { // 模式匹配条件分支
                            // 条件分支
                            ACCENT_OVERRIDE.store(0x01000000 | rgbv, Ordering::Relaxed); // 语句
                            install_style(ui.ctx()); // 调用 install_style
                            self.message = format!("强调色已应用：#{:06X}", rgbv); // 赋值 self.message
                        // 语句
                        } else if self.accent_hex.trim().is_empty() { // 否则若满足条件
                            // 条件分支
                            ACCENT_OVERRIDE.store(0, Ordering::Relaxed); // 语句
                            install_style(ui.ctx()); // 调用 install_style
                            self.message = "已恢复主题默认强调色".into(); // 语句
                        } else { // 否则分支
                            // 语句
                            self.message = "强调色格式无效，请输入 6 位十六进制，如 FF6C37".into(); // 赋值 self.message
                            // 语句
                        } // 块结束
                    } // 块结束
                    if ui // 条件分支
                        .add( // 调用方法 add
                            // 语句
                            egui::Button::new(RichText::new("恢复默认").color(text_secondary())) // 调用 new
                                .frame(false), // 语句
                        ) // 块结束
                        .clicked() // 调用方法 clicked
                    // 语句
                    { // 开始代码块
                        // 语句
                        ACCENT_OVERRIDE.store(0, Ordering::Relaxed); // 语句
                        self.accent_hex.clear(); // 语句
                        install_style(ui.ctx()); // 调用 install_style
                    } // 块结束
                }); // 语句
                ui.add_space(6.0); // 语句
                ui.separator(); // 语句
                ui.add_space(6.0); // 语句

                // WebSocket 协议工作台
                section_title(ui, "WebSocket 工作台"); // 调用 section_title
                ui.add( // 执行语句
                    // 语句
                    egui::TextEdit::singleline(&mut self.ws_url) // 调用 singleline
                        .hint_text("ws:// 或 wss:// 地址") // 语句
                        .desired_width(f32::INFINITY), // 语句
                ); // 块结束
                ui.horizontal_wrapped(|ui| { // 执行语句
                    // 语句
                    ui.label(RichText::new("子协议").color(text_secondary()).size(12.0)); // 语句
                    ui.add( // 执行语句
                        // 语句
                        egui::TextEdit::singleline(&mut self.ws_subprotocol) // 调用 singleline
                            .desired_width(110.0) // 语句
                            .hint_text("可选"), // 语句
                    ); // 块结束
                    ui.checkbox( // 执行语句
                        &mut self.ws_binary, // 执行语句
                        RichText::new("二进制发送").color(text_secondary()), // 执行语句
                    ); // 语句
                }); // 语句
                ui.label( // 执行语句
                    RichText::new("自定义请求头（每行 K: V）") // 执行语句
                        .color(text_secondary()) // 调用方法 color
                        .size(11.5), // 调用方法 size
                ); // 语句
                ui.add( // 执行语句
                    // 语句
                    egui::TextEdit::multiline(&mut self.ws_headers) // 调用 multiline
                        .desired_rows(2) // 语句
                        .desired_width(f32::INFINITY) // 语句
                        .hint_text("Authorization: Bearer xxx"), // 语句
                ); // 块结束
                ui.label( // 执行语句
                    RichText::new("发送消息（每行一条）") // 执行语句
                        .color(text_secondary()) // 调用方法 color
                        .size(11.5), // 调用方法 size
                ); // 语句
                ui.add( // 执行语句
                    // 语句
                    egui::TextEdit::multiline(&mut self.ws_send) // 调用 multiline
                        .desired_rows(3) // 语句
                        .desired_width(f32::INFINITY) // 语句
                        .hint_text("{\"type\":\"ping\"}"), // 语句
                ); // 块结束
                ui.horizontal_wrapped(|ui| { // 执行语句
                    // 语句
                    ui.label(RichText::new("监听条数").color(text_secondary()).size(12.0)); // 语句
                    ui.add(egui::DragValue::new(&mut self.ws_listen).range(0..=1000)); // 语句
                    ui.label(RichText::new("等待(ms)").color(text_secondary()).size(12.0)); // 语句
                    ui.add(egui::DragValue::new(&mut self.ws_wait_ms).range(100..=120000)); // 语句
                    let label = if self.ws_busy { // 绑定变量 label
                        "连接中…" // 执行语句
                    } else { // 否则分支
                        "连接并发送" // 执行语句
                    }; // 变量 label
                    if ui // 条件分支
                        .add_enabled( // 调用方法 add_enabled
                            // 语句
                            !self.ws_busy, // 语句
                            egui::Button::new(RichText::new(label).color(Color32::WHITE).strong()) // 调用 new
                                .fill(send_blue()) // 语句
                                .rounding(Rounding::same(6.0)), // 语句
                        ) // 块结束
                        .clicked() // 调用方法 clicked
                    // 语句
                    { // 开始代码块
                        // 语句
                        self.push_action(GuiAction::SendWs); // 语句
                    } // 块结束
                }); // 语句
                if !self.ws_log.is_empty() { // 条件判断
                    // 条件分支
                    let mut ro = self.ws_log.clone(); // 变量 ro
                    ui.add( // 执行语句
                        // 语句
                        egui::TextEdit::multiline(&mut ro) // 调用 multiline
                            .code_editor() // 语句
                            .desired_rows(8) // 语句
                            .desired_width(f32::INFINITY) // 语句
                            .interactive(false), // 语句
                    ); // 块结束
                } // 块结束
                ui.add_space(6.0); // 语句
                ui.separator(); // 语句
                ui.add_space(6.0); // 语句

                // 导入
                section_title(ui, "导入集合 / 环境"); // 调用 section_title
                ui.add( // 执行语句
                    // 语句
                    egui::TextEdit::singleline(&mut self.import_path) // 调用 singleline
                        .hint_text("文件路径（.json / .yaml / curl 文本 / .har）") // 语句
                        .desired_width(f32::INFINITY), // 语句
                ); // 块结束
                ui.horizontal_wrapped(|ui| { // 执行语句
                    // 语句
                    egui::ComboBox::from_id_salt("import_fmt") // 调用 from_id_salt
                        .width(150.0) // 语句
                        .selected_text(import_format_label(&self.import_format)) // 语句
                        .show_ui(ui, |ui| { // 调用方法 show_ui
                            // 语句
                            for f in ["postman", "openapi", "curl", "har"] { // 遍历循环
                                // 循环
                                ui.selectable_value( // 执行语句
                                    // 语句
                                    &mut self.import_format, // 语句
                                    f.to_string(),           // 语句
                                    import_format_label(f),  // 调用 import_format_label
                                ); // 块结束
                            } // 块结束
                        }); // 语句
                    if ui // 条件分支
                        .add( // 调用方法 add
                            // 语句
                            egui::Button::new( // 字段/参数 egui
                                // 调用 new
                                RichText::new("导入并合并").color(Color32::WHITE).strong(), // 字段 RichText
                            ) // 块结束
                            .fill(brand()) // 语句
                            .rounding(Rounding::same(6.0)), // 语句
                        ) // 块结束
                        .clicked() // 调用方法 clicked
                    // 语句
                    { // 开始代码块
                        // 语句
                        self.push_action(GuiAction::ImportNow); // 语句
                    } // 块结束
                }); // 语句
                ui.add_space(6.0); // 语句
                ui.separator(); // 语句
                ui.add_space(6.0); // 语句

                // cURL 粘贴导入
                section_title(ui, "从 cURL 导入（粘贴）"); // 调用 section_title
                ui.add( // 语句
                    egui::TextEdit::multiline(&mut self.curl_input) // 调用 multiline
                        .desired_rows(3) // 语句
                        .code_editor() // 语句
                        .desired_width(f32::INFINITY) // 语句
                        .hint_text("粘贴 curl 命令，例如：\ncurl -X POST 'https://api.test/x' -H 'Content-Type: application/json' -d '{\"a\":1}'"), // 语句
                ); // 块结束
                if ui // 条件分支
                    .add( // 调用方法 add
                        // 语句
                        egui::Button::new( // 字段/参数 egui
                            // 调用 new
                            RichText::new("解析为新标签").color(Color32::WHITE).strong(), // 字段 RichText
                        ) // 块结束
                        .fill(brand()) // 语句
                        .rounding(Rounding::same(6.0)), // 语句
                    ) // 块结束
                    .clicked() // 调用方法 clicked
                // 语句
                { // 开始代码块
                    // 语句
                    self.push_action(GuiAction::ImportCurlToTab); // 语句
                } // 块结束
                ui.add_space(6.0); // 语句
                ui.separator(); // 语句
                ui.add_space(6.0); // 语句

                // Runner（中文说明）
                section_title(ui, "集合运行器"); // 调用 section_title
                let cur = self // 变量 cur
                    .coll_files // 语句
                    .get(self.coll_sel) // 语句
                    .map(file_name) // 语句
                    .unwrap_or_else(|| "（无集合）".into()); // 语句
                ui.label( // 执行语句
                    // 语句
                    RichText::new(format!("当前集合：{}", cur)) // 调用 new
                        .color(text_secondary()) // 语句
                        .size(12.0), // 语句
                ); // 块结束
                ui.horizontal_wrapped(|ui| { // 执行语句
                    // 语句
                    ui.label(RichText::new("迭代").color(text_secondary()).size(12.0)); // 语句
                    ui.add(egui::DragValue::new(&mut self.run_iterations).range(1..=1000)); // 语句
                    ui.checkbox( // 执行语句
                        &mut self.run_bail, // 执行语句
                        RichText::new("失败即停").color(text_secondary()), // 执行语句
                    ); // 语句
                }); // 语句
                let label = if self.run_inflight { // 绑定变量 label
                    "运行中…" // 执行语句
                } else { // 否则分支
                    "运行集合" // 执行语句
                }; // 变量 label
                if ui // 条件分支
                    .add_enabled( // 调用方法 add_enabled
                        // 语句
                        !self.run_inflight, // 语句
                        egui::Button::new(RichText::new(label).color(Color32::WHITE).strong()) // 调用 new
                            .fill(send_blue()) // 语句
                            .rounding(Rounding::same(6.0)), // 语句
                    ) // 块结束
                    .clicked() // 调用方法 clicked
                // 语句
                { // 开始代码块
                    // 语句
                    self.push_action(GuiAction::RunCurrentCollection); // 语句
                } // 块结束
                if !self.run_result.is_empty() { // 条件判断
                    // 条件分支
                    egui::ScrollArea::vertical() // 调用 vertical
                        .id_salt("runres") // 语句
                        .max_height(160.0) // 语句
                        .auto_shrink([false, false]) // 语句
                        .show(ui, |ui| { // 调用方法 show
                            // 语句
                            let mut ro = self.run_result.clone(); // 变量 ro
                            ui.add( // 执行语句
                                // 语句
                                egui::TextEdit::multiline(&mut ro) // 调用 multiline
                                    .code_editor() // 语句
                                    .desired_rows(6) // 语句
                                    .desired_width(f32::INFINITY) // 语句
                                    .interactive(false), // 语句
                            ); // 块结束
                        }); // 语句
                } // 块结束
                ui.add_space(6.0); // 语句
                ui.separator(); // 语句
                ui.add_space(6.0); // 语句

                // 代码生成
                section_title(ui, "代码生成（当前标签）"); // 调用 section_title
                ui.horizontal_wrapped(|ui| { // 执行语句
                    // 语句
                    egui::ComboBox::from_id_salt("codegen_lang") // 调用 from_id_salt
                        .selected_text(&self.codegen_lang) // 语句
                        .show_ui(ui, |ui| { // 调用方法 show_ui
                            // 语句
                            for l in [ // 遍历循环
                                // 循环
                                "curl", // 执行语句
                                "http", // 执行语句
                                "python", // 执行语句
                                "js", // 执行语句
                                "nodejs", // 执行语句
                                "go", // 执行语句
                                "rust", // 执行语句
                                "java", // 语句
                                "csharp", // 执行语句
                                "php", // 执行语句
                                "ruby", // 执行语句
                                "powershell", // 执行语句
                                "swift", // 语句
                            ] { // 执行语句
                                // 语句
                                ui.selectable_value(&mut self.codegen_lang, l.to_string(), l); // 执行语句
                                // 语句
                            } // 块结束
                        }); // 语句
                    if ui // 条件分支
                        .add( // 调用方法 add
                            // 语句
                            egui::Button::new(RichText::new("生成").color(Color32::WHITE).strong()) // 调用 new
                                .fill(brand()) // 语句
                                .rounding(Rounding::same(6.0)), // 语句
                        ) // 块结束
                        .clicked() // 调用方法 clicked
                    // 语句
                    { // 开始代码块
                        // 语句
                        self.generate_code(); // 语句
                    } // 块结束
                    if !self.codegen_out.is_empty() // 条件分支
                        && ui // 语句
                            .add( // 语句
                                egui::Button::new(RichText::new("复制").color(text_secondary())) // 调用 new
                                    .frame(false), // 语句
                            ) // 块结束
                            .clicked() // 调用方法 clicked
                    // 语句
                    { // 开始代码块
                        // 语句
                        ui.output_mut(|o| o.copied_text = self.codegen_out.clone()); // 赋值 ui.output_mut(|o| o.c...
                        // 语句
                    } // 块结束
                    if ui // 条件分支
                        .add( // 调用方法 add
                            // 语句
                            egui::Button::new( // 字段/参数 egui
                                // 调用 new
                                RichText::new("保存为文件").color(text_secondary()), // 字段 RichText
                            ) // 块结束
                            .frame(false), // 语句
                        ) // 块结束
                        .on_hover_text("把生成的代码/命令保存到 ~/.postman-rs/exports/") // 语句
                        .clicked() // 调用方法 clicked
                    // 语句
                    { // 开始代码块
                        // 语句
                        self.push_action(GuiAction::SaveCodegenToFile); // 语句
                    } // 块结束
                }); // 语句
                if !self.codegen_out.is_empty() { // 条件判断
                    // 条件分支
                    let mut ro = self.codegen_out.clone(); // 变量 ro
                    ui.add( // 执行语句
                        // 语句
                        egui::TextEdit::multiline(&mut ro) // 调用 multiline
                            .code_editor() // 语句
                            .desired_rows(10) // 语句
                            .desired_width(f32::INFINITY) // 语句
                            .interactive(false), // 语句
                    ); // 块结束
                } // 块结束
                ui.add_space(6.0); // 语句
                ui.separator(); // 语句
                ui.add_space(6.0); // 语句

                // Cookie 管理器
                section_title(ui, "Cookie 管理器"); // 调用 section_title
                let cookies = self.cookies_snapshot.clone(); // 变量 cookies
                if cookies.is_empty() { // 条件判断
                    // 条件分支
                    ui.label( // 执行语句
                        RichText::new("暂无已保存的 Cookie。") // 执行语句
                            .color(text_secondary()) // 调用方法 color
                            .size(11.0), // 调用方法 size
                    ); // 语句
                } else { // 否则分支
                    // 语句
                    egui::ScrollArea::vertical() // 调用 vertical
                        .id_salt("cookielist") // 语句
                        .max_height(150.0) // 语句
                        .auto_shrink([false, false]) // 语句
                        .show(ui, |ui| { // 调用方法 show
                            // 语句
                            let mut del: Option<(String, String)> = None; // 变量 del
                            egui::Grid::new("cookiegrid") // 调用 new
                                .num_columns(3) // 语句
                                .striped(true) // 语句
                                .spacing([8.0, 4.0]) // 语句
                                .show(ui, |ui| { // 调用方法 show
                                    // 语句
                                    for (host, name, value) in &cookies { // 遍历循环
                                        // 循环
                                        ui.label( // 执行语句
                                            // 语句
                                            RichText::new(host).color(text_primary()).size(11.0), // 字段 RichText
                                        ); // 块结束
                                        ui.label( // 语句
                                            RichText::new(format!("{}={}", name, value)) // 调用 new
                                                .color(text_secondary()) // 语句
                                                .size(11.0), // 语句
                                        ); // 块结束
                                        if ui // 条件分支
                                            .add( // 调用方法 add
                                                // 语句
                                                egui::Button::new( // 字段/参数 egui
                                                    // 调用 new
                                                    RichText::new("×").color(text_secondary()), // 字段 RichText
                                                ) // 块结束
                                                .frame(false), // 语句
                                            ) // 块结束
                                            .clicked() // 调用方法 clicked
                                        // 语句
                                        { // 开始代码块
                                            // 语句
                                            del = Some((host.clone(), name.clone())); // 赋值 del
                                            // 语句
                                        } // 块结束
                                        ui.end_row(); // 语句
                                    } // 块结束
                                }); // 语句
                            if let Some((h, n)) = del { // 模式匹配条件分支
                                // 条件分支
                                self.push_action(GuiAction::CookieDelete { host: h, name: n }); // 调用 cookie_delete
                                ui.ctx().request_repaint(); // 语句
                            } // 块结束
                        }); // 语句
                } // 块结束
                ui.horizontal_wrapped(|ui| { // 执行语句
                    // 语句
                    ui.add( // 执行语句
                        // 语句
                        egui::TextEdit::singleline(&mut self.cookie_new_host) // 调用 singleline
                            .desired_width(110.0) // 语句
                            .hint_text("域名 host"), // 语句
                    ); // 块结束
                    ui.add( // 执行语句
                        // 语句
                        egui::TextEdit::singleline(&mut self.cookie_new_kv) // 调用 singleline
                            .desired_width(140.0) // 语句
                            .hint_text("name=value"), // 语句
                    ); // 块结束
                    if ui // 条件分支
                        .add( // 调用方法 add
                            // 语句
                            egui::Button::new( // 字段/参数 egui
                                // 调用 new
                                RichText::new("添加/覆盖").color(Color32::WHITE).strong(), // 字段 RichText
                            ) // 块结束
                            .fill(brand()) // 语句
                            .rounding(Rounding::same(6.0)), // 语句
                        ) // 块结束
                        .clicked() // 调用方法 clicked
                    // 语句
                    { // 开始代码块
                        // 语句
                        match self.cookie_new_kv.split_once('=') { // 分支匹配
                            Some((n, v)) // 调用 Some
                                if !self.cookie_new_host.trim().is_empty() // 条件分支
                                    && !n.trim().is_empty() => // 匹配分支
                            { // 语句
                                self.push_action(GuiAction::CookieSet { host: self.cookie_new_host.trim().to_string(), name: n.trim().to_string(), value: v.trim().to_string() }); // 调用 cookie_set
                                self.cookie_new_kv.clear(); // 语句
                                self.message = "Cookie 已保存".into(); // 语句
                                ui.ctx().request_repaint(); // 语句
                            } // 块结束
                            _ => self.message = "请输入域名与 name=value".into(), // 匹配分支
                        } // 块结束
                    } // 块结束
                }); // 语句
                if ui // 条件分支
                    .add( // 调用方法 add
                        // 语句
                        egui::Button::new( // 字段/参数 egui
                            // 调用 new
                            RichText::new("清空全部 Cookie") // 调用 new
                                .color(Color32::from_rgb(235, 32, 19)), // 语句
                        ) // 块结束
                        .frame(false), // 语句
                    ) // 块结束
                    .clicked() // 调用方法 clicked
                // 语句
                { // 开始代码块
                    // 语句
                    self.push_action(GuiAction::CookieClear); // 调用 cookie_clear
                    self.message = "已清空全部 Cookie".into(); // 语句
                    ui.ctx().request_repaint(); // 语句
                } // 块结束
                ui.add_space(6.0); // 语句
                ui.separator(); // 语句
                ui.add_space(6.0); // 语句
                ui.label( // 语句
                    RichText::new("提示：Mock / 性能测试 / WebSocket / SSE / MQTT / GraphQL 也已提供 CLI 子命令（pmrs mock / perf / ws / sse / mqtt / graphql），详见 README。") // 调用 new
                        .color(text_secondary()) // 语句
                        .size(11.0), // 语句
                ); // 块结束
            }); // 语句
    } // 块结束
      // ---- 主区域 -----------------------------------------------------------
} // 结束代码块
