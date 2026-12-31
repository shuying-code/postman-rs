//! Response viewer panel: status bar, timing breakdown, pretty/raw/preview/cookies/tests.（中文说明：响应、测试）
use crate::state::*; // 引入模块 crate::state::*
use crate::theme::*; // 引入模块 crate::theme::*
use egui::{Color32, RichText, Rounding, Stroke}; // 引入模块 egui::

impl GuiApp { // 实现方法或特征
    pub(crate) fn ui_response(&mut self, ui: &mut egui::Ui) { // 定义公开函数 ui_response
        // 函数 ui_response
        let active = self.active; // 变量 active
        let examples = self.examples_for_active(); // 变量 examples
        let mut save_ex = false; // 变量 save_ex
        let mut load_ex: Option<usize> = None; // 变量 load_ex
        let tab = &mut self.tabs[active]; // 变量 tab
        let has_resp = tab.response.is_some(); // 变量 has_resp
        let mut pretty = tab.pretty; // 变量 pretty
        let mut copy_clicked = false; // 变量 copy_clicked
        let mut save_file = false; // 变量 save_file
        let body_clone = tab // 绑定变量 body_clone
            .response // 调用方法 response
            .as_ref() // 调用方法 as_ref
            .map(|r| r.body.clone()) // 映射转换值
            .unwrap_or_default(); // 变量 body_clone
        ui.horizontal(|ui| { // 执行语句
            // 语句
            match (&tab.response, &tab.error) { // 模式匹配分支
                // 分支匹配
                (Some(r), _) => { // 匹配分支处理
                    // 匹配分支
                    let c = status_color(r.code); // 变量 c
                    egui::Frame::none() // 调用 none
                        .fill(Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), 34)) // 语句
                        .rounding(Rounding::same(R_SM)) // 语句
                        .inner_margin(egui::Margin::symmetric(10.0, 3.0)) // 语句
                        .show(ui, |ui| { // 调用方法 show
                            // 语句
                            ui.label( // 执行语句
                                // 语句
                                RichText::new(format!("{} {}", r.code, r.status)) // 调用 new
                                    .color(c) // 语句
                                    .size(12.0) // 语句
                                    .strong(), // 语句
                            ); // 块结束
                        }); // 语句
                    ui.add_space(8.0); // 语句
                    ui.label( // 执行语句
                        // 语句
                        RichText::new(format!("耗时 {} ms", r.elapsed_ms)) // 调用 new
                            .color(text_secondary()) // 语句
                            .size(11.5), // 语句
                    ); // 块结束
                    ui.add_space(7.0); // 语句
                    ui.label( // 执行语句
                        // 语句
                        RichText::new(format!("大小 {}", human_size(r.body.len()))) // 调用 new
                            .color(text_secondary()) // 语句
                            .size(11.5), // 语句
                    ); // 块结束
                } // 块结束
                (None, Some(e)) => { // 匹配分支处理
                    // 匹配分支
                    ui.label( // 执行语句
                        // 语句
                        RichText::new(format!("错误：{}", e)) // 调用 new
                            .color(Color32::from_rgb(235, 32, 19)), // 语句
                    ); // 块结束
                } // 块结束
                (None, None) => { // 匹配分支处理
                    // 匹配分支
                    ui.label(RichText::new(&tab.status).color(text_secondary())); // 执行语句
                    // 语句
                } // 块结束
            } // 块结束
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { // 执行语句
                // 语句
                if has_resp { // 条件判断
                    // 条件分支
                    if ui // 条件分支
                        .add( // 调用方法 add
                            // 语句
                            egui::Button::new( // 字段/参数 egui
                                // 调用 new
                                RichText::new("保存为示例") // 执行语句
                                    .color(text_secondary()) // 调用方法 color
                                    .size(12.0), // 字段 RichText
                            ) // 块结束
                            .frame(false), // 语句
                        ) // 块结束
                        .clicked() // 调用方法 clicked
                    // 语句
                    { // 开始代码块
                        // 语句
                        save_ex = true; // 语句
                    } // 块结束
                    if ui // 条件分支
                        .add( // 调用方法 add
                            // 语句
                            egui::Button::new(RichText::new("复制").color(text_secondary())) // 调用 new
                                .frame(false), // 语句
                        ) // 块结束
                        .clicked() // 调用方法 clicked
                    // 语句
                    { // 开始代码块
                        // 语句
                        copy_clicked = true; // 语句
                    } // 块结束
                    ui.checkbox(&mut pretty, RichText::new("美化").color(text_secondary())); // 执行语句
                    // 语句
                } // 块结束
            }); // 语句
        }); // 语句
        if has_resp { // 条件判断
            // 条件分支
            ui.add_space(4.0); // 语句
            ui.horizontal(|ui| { // 执行语句
                // 语句
                ui.label( // 执行语句
                    // 语句
                    RichText::new("保存响应到文件：") // 调用 new
                        .color(text_secondary()) // 语句
                        .size(11.5), // 语句
                ); // 块结束
                ui.add( // 语句
                    egui::TextEdit::singleline(&mut self.resp_save_path) // 调用 singleline
                        .desired_width(300.0) // 语句
                        .hint_text("留空 = ~/.postman-rs/downloads/response_<时间>.txt"), // 语句
                ); // 块结束
                if ui // 条件分支
                    .add( // 调用方法 add
                        // 语句
                        egui::Button::new(RichText::new("保存").color(Color32::WHITE).strong()) // 调用 new
                            .fill(brand()) // 语句
                            .rounding(Rounding::same(6.0)), // 语句
                    ) // 块结束
                    .clicked() // 调用方法 clicked
                // 语句
                { // 开始代码块
                    // 语句
                    save_file = true; // 语句
                } // 块结束
            }); // 语句
        } // 块结束
        if !examples.is_empty() { // 条件判断
            // 条件分支
            ui.add_space(4.0); // 语句
            ui.horizontal(|ui| { // 执行语句
                // 语句
                ui.label(RichText::new("示例：").color(text_secondary()).size(11.5)); // 语句
                for (i, ex) in examples.iter().enumerate() { // 遍历循环
                    // 循环
                    if ui.small_button(&ex.name).clicked() { // 条件判断
                        // 条件分支
                        load_ex = Some(i); // 语句
                    } // 块结束
                } // 块结束
            }); // 语句
        } // 块结束
        tab.pretty = pretty; // 语句
        if copy_clicked { // 条件判断
            // 条件分支
            ui.output_mut(|o| o.copied_text = body_clone.clone()); // 语句
        } // 块结束
        ui.add_space(6.0); // 语句
        underline_tabs( // 调用 underline_tabs
            // 调用 underline_tabs
            ui,                                               // 语句
            &mut tab.resp_subtab,                             // 语句
            &["响应体", "响应头", "Cookies", "测试", "计时"], // 语句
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
        if let Some(r) = &tab.response { // 模式匹配条件分支
            // 条件分支
            match tab.resp_subtab { // 模式匹配分支
                // 分支匹配
                0 => { // 匹配分支处理
                    // 匹配分支
                    let text = if tab.pretty { // 绑定变量 text
                        // 变量 text
                        pretty_body(&r.body) // 调用 pretty_body
                    } else { // 否则分支
                        // 语句
                        r.body.clone() // 语句
                    }; // 块结束
                    let is_json = serde_json::from_str::<serde_json::Value>(&text).is_ok(); // 变量 is_json
                    egui::ScrollArea::both() // 调用 both
                        .id_salt("rbody") // 语句
                        .auto_shrink([false, false]) // 语句
                        .show(ui, |ui| { // 调用方法 show
                            // 语句
                            if is_json { // 条件判断
                                // 条件分支
                                let galley = highlight_json(ui, &text, f32::INFINITY); // 变量 galley
                                ui.add(egui::Label::new(galley)); // 语句
                            } else { // 否则分支
                                // 语句
                                let mut ro = text; // 变量 ro
                                ui.add( // 执行语句
                                    // 语句
                                    egui::TextEdit::multiline(&mut ro) // 调用 multiline
                                        .code_editor() // 语句
                                        .desired_rows(14) // 语句
                                        .desired_width(f32::INFINITY) // 语句
                                        .interactive(false), // 语句
                                ); // 块结束
                            } // 块结束
                        }); // 语句
                } // 块结束
                1 => { // 匹配分支处理
                    // 匹配分支
                    egui::ScrollArea::vertical() // 调用 vertical
                        .id_salt("rh") // 语句
                        .auto_shrink([false, false]) // 语句
                        .show(ui, |ui| { // 调用方法 show
                            // 语句
                            for (k, v) in &r.headers { // 遍历循环
                                // 循环
                                ui.label( // 执行语句
                                    // 语句
                                    RichText::new(format!("{}: {}", k, v)) // 调用 new
                                        .color(text_primary()) // 语句
                                        .size(12.0), // 语句
                                ); // 块结束
                            } // 块结束
                        }); // 语句
                } // 块结束
                2 => { // 匹配分支处理
                    // 匹配分支
                    let cookies: Vec<&(String, String)> = r // 变量 cookies
                        .headers // 语句
                        .iter() // 语句
                        .filter(|(k, _)| k.eq_ignore_ascii_case("set-cookie")) // 语句
                        .collect(); // 语句
                    egui::ScrollArea::vertical() // 调用 vertical
                        .id_salt("rcookies") // 语句
                        .auto_shrink([false, false]) // 语句
                        .show(ui, |ui| { // 调用方法 show
                            // 语句
                            if cookies.is_empty() { // 条件判断
                                // 条件分支
                                ui.label( // 执行语句
                                    // 语句
                                    RichText::new("此响应未设置 Cookie。").color(text_secondary()), // 字段 RichText
                                ); // 块结束
                            } // 块结束
                            for (_, v) in cookies { // 遍历循环
                                // 循环
                                ui.label( // 执行语句
                                    // 语句
                                    RichText::new(v).color(text_primary()).size(12.0), // 字段 RichText
                                ); // 块结束
                            } // 块结束
                            ui.add_space(6.0); // 语句
                            ui.label( // 语句
                                RichText::new( // 调用 new
                                    "Cookie 已持久化到 ~/.postman-rs/cookies.json（跨请求自动携带）。", // 语句
                                ) // 块结束
                                .color(text_secondary()) // 语句
                                .size(11.0), // 语句
                            ); // 块结束
                        }); // 语句
                } // 块结束
                3 => { // 匹配分支处理
                    // 匹配分支
                    let results = &tab.assertion_results; // 变量 results
                    egui::ScrollArea::vertical() // 调用 vertical
                        .id_salt("rtests") // 语句
                        .auto_shrink([false, false]) // 语句
                        .show(ui, |ui| { // 调用方法 show
                            // 语句
                            if results.is_empty() { // 条件判断
                                // 条件分支
                                ui.label( // 语句
                                    RichText::new( // 调用 new
                                        "此请求没有测试断言。可在请求区「测试」标签用 JSON 添加，或在「脚本」标签用 pm.test 编写。", // 语句
                                    ) // 块结束
                                    .color(text_secondary()), // 语句
                                ); // 块结束
                            } // 块结束
                            for t in results { // 遍历循环
                                // 循环
                                let c = if t.passed { // 绑定变量 c
                                    // 变量 c
                                    Color32::from_rgb(73, 162, 91) // 调用 from_rgb
                                } else { // 否则分支
                                    // 语句
                                    Color32::from_rgb(235, 32, 19) // 调用 from_rgb
                                }; // 块结束
                                ui.horizontal(|ui| { // 执行语句
                                    // 语句
                                    ui.label( // 执行语句
                                        // 语句
                                        RichText::new(if t.passed { "✓" } else { "✗" }) // 调用 new
                                            .color(c) // 语句
                                            .strong(), // 语句
                                    ); // 块结束
                                    ui.label(RichText::new(&t.name).color(text_primary())); // 语句
                                    if !t.detail.is_empty() { // 条件判断
                                        // 条件分支
                                        ui.label( // 语句
                                            RichText::new(&t.detail) // 调用 new
                                                .color(text_secondary()) // 语句
                                                .size(11.0), // 语句
                                        ); // 块结束
                                    } // 块结束
                                }); // 语句
                            } // 块结束
                            for t in &tab.script_results { // 遍历循环
                                // 循环
                                let c = if t.passed { // 绑定变量 c
                                    // 变量 c
                                    Color32::from_rgb(73, 162, 91) // 调用 from_rgb
                                } else { // 否则分支
                                    // 语句
                                    Color32::from_rgb(235, 32, 19) // 调用 from_rgb
                                }; // 块结束
                                ui.horizontal(|ui| { // 执行语句
                                    // 语句
                                    ui.label( // 执行语句
                                        // 语句
                                        RichText::new(if t.passed { "✓" } else { "✗" }) // 调用 new
                                            .color(c) // 语句
                                            .strong(), // 语句
                                    ); // 块结束
                                    ui.label(RichText::new(&t.name).color(text_primary())); // 语句
                                    if let Some(e) = &t.error { // 模式匹配条件分支
                                        // 条件分支
                                        if !e.is_empty() { // 条件判断
                                            // 条件分支
                                            ui.label( // 语句
                                                RichText::new(e) // 调用 new
                                                    .color(text_secondary()) // 语句
                                                    .size(11.0), // 语句
                                            ); // 块结束
                                        } // 块结束
                                    } // 块结束
                                }); // 语句
                            } // 块结束
                        }); // 语句
                } // 块结束
                _ => { // 匹配分支处理
                    // 匹配分支
                    egui::ScrollArea::vertical() // 调用 vertical
                        .id_salt("rtiming") // 语句
                        .auto_shrink([false, false]) // 语句
                        .show(ui, |ui| { // 调用方法 show
                            // 语句
                            ui.label( // 执行语句
                                // 语句
                                RichText::new(format!("总耗时：{} ms", r.elapsed_ms)) // 调用 new
                                    .color(text_primary()) // 语句
                                    .strong(), // 语句
                            ); // 块结束
                            ui.add_space(4.0); // 语句
                            let mut line = |label: &str, v: Option<u128>| { // 声明可变变量 line
                                // 变量 line
                                if let Some(ms) = v { // 模式匹配条件分支
                                    // 条件分支
                                    ui.label( // 执行语句
                                        // 语句
                                        RichText::new(format!("{}：{} ms", label, ms)) // 调用 new
                                            .color(text_secondary()) // 语句
                                            .size(11.5), // 语句
                                    ); // 块结束
                                } // 块结束
                            }; // 块结束
                            line("DNS 解析", r.dns_ms); // 调用 line
                            line("TCP 连接", r.tcp_ms); // 调用 line
                            line("首字节 (TTFB，含 TLS/服务器)", r.ttfb_ms); // 调用 line
                            line("内容下载", r.download_ms); // 调用 line
                            ui.label( // 语句
                                RichText::new("说明：DNS/TCP 为独立探测阶段（近似值）；TLS 握手包含在首字节耗时内。") // 调用 new
                                    .color(text_secondary()) // 语句
                                    .size(11.0), // 语句
                            ); // 块结束
                            if r.binary { // 条件判断
                                // 条件分支
                                ui.label( // 执行语句
                                    // 语句
                                    RichText::new("响应体为二进制，已以 Base64 显示。") // 调用 new
                                        .color(text_secondary()) // 语句
                                        .size(11.0), // 语句
                                ); // 块结束
                            } // 块结束
                        }); // 语句
                } // 块结束
            } // 块结束
        } else { // 否则分支
            // 语句
            ui.add_space(22.0); // 语句
            ui.vertical_centered(|ui| { // 执行语句
                // 语句
                ui.label( // 执行语句
                    // 语句
                    RichText::new("尚无响应") // 调用 new
                        .color(text_primary()) // 语句
                        .size(14.0) // 语句
                        .strong(), // 语句
                ); // 块结束
                ui.add_space(4.0); // 语句
                ui.label( // 执行语句
                    // 语句
                    RichText::new("填好请求后点击「发送」，响应会显示在这里") // 调用 new
                        .color(text_secondary()) // 语句
                        .size(12.0), // 语句
                ); // 块结束
                if !tab.status.is_empty() { // 条件判断
                    // 条件分支
                    ui.add_space(4.0); // 语句
                    ui.label( // 执行语句
                        RichText::new(&tab.status) // 执行语句
                            .color(text_secondary()) // 调用方法 color
                            .size(11.5), // 调用方法 size
                    ); // 语句
                } // 块结束
            }); // 语句
        } // 块结束
        if let Some(i) = load_ex { // 模式匹配条件分支
            // 条件分支
            if let Some(ex) = examples.get(i) { // 模式匹配条件分支
                // 条件分支
                tab.response = Some(example_to_record(ex)); // 语句
                tab.status = format!( // 赋值 tab.status
                    // 语句
                    "示例 {} {}",                          // 语句
                    ex.code.unwrap_or(0),                  // 语句
                    ex.status.clone().unwrap_or_default()  // 语句
                ); // 块结束
                tab.resp_subtab = 0; // 语句
            } // 块结束
        } // 块结束
        if save_ex { // 条件判断
            // 条件分支
            self.save_example(); // 语句
        } // 块结束
        if save_file { // 条件判断
            // 条件分支
            self.push_action(GuiAction::SaveResponseToFile { body: body_clone }); // 语句
        } // 块结束
    } // 块结束
} // 块结束
