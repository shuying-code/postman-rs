//! Sidebar panels: collections tree, environments, globals, history, and console.（中文说明）
use crate::state::*; // 引入模块 crate::state::*
use crate::theme::*; // 引入模块 crate::theme::*
use egui::{Color32, RichText, Rounding, Stroke}; // 引入模块 egui::
use pmrs_domain::model::{Header, Item, ResponseExample}; // 引入模块 pmrs_domain::model::

impl GuiApp { // 实现方法或特征
    pub(crate) fn ui_sidebar(&mut self, ctx: &egui::Context) { // 定义公开函数 ui_sidebar
        // 函数 ui_sidebar
        // 使用固定宽度（而非 resizable 的 SidePanel）：后者会把内容 1~2px 的溢出
        // 记忆为新的面板宽度，导致每次重绘/鼠标移动时左栏不断变宽。这里自行维护宽度，
        // 并在右缘绘制一个可拖拽手柄来保留手动调整能力。
        let w = self.side_w.clamp(240.0, 520.0); // 变量 w
        egui::SidePanel::left("side") // 调用 left
            .resizable(false) // 语句
            .exact_width(w) // 语句
            .frame( // 调用方法 frame
                // 语句
                egui::Frame::none() // 调用 none
                    .fill(bg_side()) // 语句
                    .inner_margin(egui::Margin::same(12.0)), // 语句
            ) // 块结束
            .show(ctx, |ui| { // 调用方法 show
                // 语句
                segmented( // 调用 segmented
                    // 调用 segmented
                    ui,                                                  // 语句
                    &mut self.sidebar_section,                           // 语句
                    &["集合", "环境", "全局", "历史", "工具", "控制台"], // 语句
                ); // 块结束
                ui.add_space(10.0); // 语句
                match self.sidebar_section { // 模式匹配分支
                    // 分支匹配
                    0 => self.ui_side_collections(ui), // 匹配分支
                    1 => self.ui_side_env(ui),         // 匹配分支
                    2 => self.ui_side_globals(ui),     // 匹配分支
                    3 => self.ui_side_history(ui),     // 匹配分支
                    5 => self.ui_side_console(ui),     // 匹配分支
                    _ => self.ui_side_tools(ui),       // 匹配分支
                } // 块结束
                  // 右侧细边框
                let r = ui.max_rect(); // 变量 r
                ui.painter() // 语句
                    .vline( // 调用方法 vline
                        r.right(), // 执行语句
                        r.top()..=r.bottom(), // 执行语句
                        Stroke::new(1.0_f32, border()), // 执行语句
                    ); // 语句

                // 自绘拖拽手柄（位于面板外缘的 12px 留白内）
                let edge = r.right() + 11.0; // 变量 edge
                let handle = egui::Rect::from_min_max( // 绑定变量 handle
                    // 变量 handle
                    egui::pos2(edge - 4.0, r.top()),    // 字段 egui
                    egui::pos2(edge + 4.0, r.bottom()), // 字段 egui
                ); // 块结束
                let hr = ui.interact(handle, ui.id().with("side_resize"), egui::Sense::drag()); // 变量 hr
                if hr.hovered() || hr.dragged() { // 条件判断
                    // 条件分支
                    ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal); // 执行语句
                    // 语句
                } // 块结束
                if hr.dragged() { // 条件判断
                    // 条件分支
                    self.side_w = (self.side_w + hr.drag_delta().x).clamp(240.0, 520.0); // 赋值 self.side_w
                    // 语句
                } // 块结束
            }); // 语句
    } // 块结束
    pub(crate) fn ui_side_collections(&mut self, ui: &mut egui::Ui) { // 定义公开函数 ui_side_collections
        // 函数 ui_side_collections
        section_title(ui, "集合"); // 调用 section_title
        ui.add_space(6.0); // 语句
        let cur = self // 变量 cur
            .coll_files // 语句
            .get(self.coll_sel) // 语句
            .map(file_name) // 语句
            .unwrap_or_else(|| "（无集合）".into()); // 语句
        let mut changed = false; // 变量 changed
        egui::ComboBox::from_id_salt("coll_sel") // 调用 from_id_salt
            .width(ui.available_width()) // 语句
            .selected_text(RichText::new(cur).color(text_primary()).size(12.5)) // 语句
            .show_ui(ui, |ui| { // 调用方法 show_ui
                // 语句
                for i in 0..self.coll_files.len() { // 遍历循环
                    // 循环
                    if ui // 条件分支
                        .selectable_value(&mut self.coll_sel, i, file_name(&self.coll_files[i])) // 语句
                        .clicked() // 调用方法 clicked
                    // 语句
                    { // 开始代码块
                        // 语句
                        changed = true; // 语句
                    } // 块结束
                } // 块结束
            }); // 语句
        if changed { // 条件判断
            // 条件分支
            self.push_action(GuiAction::LoadRequests); // 语句
        } // 块结束
          // 新建集合
        ui.add_space(4.0); // 语句
        ui.horizontal_wrapped(|ui| { // 执行语句
            // 语句
            let w = (ui.available_width() - 76.0).max(60.0); // 变量 w
            ui.add( // 执行语句
                // 语句
                egui::TextEdit::singleline(&mut self.coll_new_name) // 调用 singleline
                    .hint_text("新集合名称") // 语句
                    .desired_width(w), // 语句
            ); // 块结束
            if ui // 条件分支
                .add( // 调用方法 add
                    // 语句
                    egui::Button::new(RichText::new("＋集合").color(brand())) // 调用 new
                        .fill(brand_soft()) // 语句
                        .rounding(Rounding::same(6.0)), // 语句
                ) // 块结束
                .clicked() // 调用方法 clicked
            // 语句
            { // 开始代码块
                // 语句
                self.push_action(GuiAction::CreateCollection); // 语句
            } // 块结束
        }); // 语句
        if ui // 条件分支
            .add( // 调用方法 add
                // 语句
                egui::Button::new( // 字段/参数 egui
                    // 调用 new
                    RichText::new("删除当前集合").color(Color32::from_rgb(235, 32, 19)), // 字段 RichText
                ) // 块结束
                .frame(false), // 语句
            ) // 块结束
            .clicked() // 调用方法 clicked
        // 语句
        { // 开始代码块
            // 语句
            let name = self // 变量 name
                .coll_files // 语句
                .get(self.coll_sel) // 语句
                .map(|p| file_name(p)) // 语句
                .unwrap_or_else(|| "（当前集合）".into()); // 语句
            self.pending_delete = Some(PendingDelete::Collection { name }); // 语句
        } // 块结束
        ui.add_space(6.0); // 语句
        egui::Frame::none() // 调用 none
            .fill(mix(bg_side(), text_primary(), 0.05)) // 语句
            .rounding(Rounding::same(R_MD)) // 语句
            .inner_margin(egui::Margin::symmetric(10.0, 5.0)) // 语句
            .show(ui, |ui| { // 调用方法 show
                // 语句
                ui.add( // 执行语句
                    // 语句
                    egui::TextEdit::singleline(&mut self.side_search) // 调用 singleline
                        .frame(false) // 语句
                        .hint_text("筛选请求…") // 语句
                        .desired_width(f32::INFINITY), // 语句
                ); // 块结束
            }); // 语句
        ui.add_space(6.0); // 语句
        let q = if self.top_search.trim().is_empty() { // 绑定变量 q
            // 变量 q
            self.side_search.to_lowercase() // 语句
        } else { // 否则分支
            // 语句
            self.top_search.to_lowercase() // 语句
        }; // 块结束
           // 集合树快照
        let rows = self // 变量 rows
            .tree // 语句
            .as_ref() // 语句
            .map(|c| { // 映射转换值
                // 语句
                let mut r = Vec::new(); // 变量 r
                let mut p = Vec::new(); // 变量 p
                collect_rows(&c.item, 0, &mut p, &mut r); // 调用 collect_rows
                r // 语句
            }) // 语句
            .unwrap_or_default(); // 语句
        let ren = self.rename_path.clone(); // 变量 ren
        let mut clicked: Option<Vec<usize>> = None; // 变量 clicked
        let mut del: Option<(Vec<usize>, String)> = None; // 变量 del
        let mut dup: Option<Vec<usize>> = None; // 变量 dup
        let mut up: Option<Vec<usize>> = None; // 变量 up
        let mut down: Option<Vec<usize>> = None; // 变量 down
        let mut start_rename: Option<(Vec<usize>, String, bool)> = None; // path,name,is_commit（声明可变变量 start_rename）
        let mut do_new_folder = false; // 变量 do_new_folder
        egui::ScrollArea::vertical() // 调用 vertical
            .id_salt("reqtree") // 语句
            .auto_shrink([false, false]) // 语句
            .show(ui, |ui| { // 调用方法 show
                // 语句
                ui.horizontal_wrapped(|ui| { // 执行语句
                    // 语句
                    let w = (ui.available_width() - 86.0).max(50.0); // 变量 w
                    ui.add( // 执行语句
                        // 语句
                        egui::TextEdit::singleline(&mut self.folder_name) // 调用 singleline
                            .hint_text("新文件夹名") // 语句
                            .desired_width(w), // 语句
                    ); // 块结束
                    if ui // 条件分支
                        .add( // 调用方法 add
                            // 语句
                            egui::Button::new(RichText::new("＋文件夹").color(brand())) // 调用 new
                                .fill(brand_soft()) // 语句
                                .rounding(Rounding::same(6.0)), // 语句
                        ) // 块结束
                        .clicked() // 调用方法 clicked
                    // 语句
                    { // 开始代码块
                        // 语句
                        do_new_folder = true; // 语句
                    } // 块结束
                }); // 语句
                if rows.is_empty() { // 条件判断
                    // 条件分支
                    ui.label( // 执行语句
                        RichText::new("（此集合暂无请求）") // 执行语句
                            .color(text_secondary()) // 调用方法 color
                            .size(12.0), // 调用方法 size
                    ); // 语句
                } // 块结束
                for row in &rows { // 遍历循环
                    // 循环
                    if !q.is_empty() // 条件分支
                        && !row.name.to_lowercase().contains(&q) // 语句
                        && !row // 语句
                            .method // 语句
                            .as_deref() // 语句
                            .unwrap_or("") // 语句
                            .to_lowercase() // 语句
                            .contains(&q) // 调用方法 contains
                    // 语句
                    { // 开始代码块
                        // 语句
                        continue; // 语句
                    } // 块结束
                    let ind = row.depth as f32 * 14.0; // 变量 ind
                    ui.horizontal_wrapped(|ui| { // 执行语句
                        // 语句
                        ui.add_space(ind); // 语句
                        if row.is_folder { // 条件判断
                            // 条件分支
                            ui.label(RichText::new("📁").size(13.0)); // 语句
                        } else { // 否则分支
                            // 语句
                            method_pill(ui, row.method.as_deref().unwrap_or("GET")); // 调用 method_pill
                            // 调用 method_pill
                        } // 块结束
                        if ren.as_deref() == Some(row.path.as_slice()) { // 条件判断
                            // 条件分支
                            ui.add( // 执行语句
                                // 语句
                                egui::TextEdit::singleline(&mut self.rename_text) // 调用 singleline
                                    .desired_width(130.0), // 语句
                            ); // 块结束
                            if ui.small_button("确定").clicked() { // 条件判断
                                // 条件分支
                                start_rename = // 语句
                                    Some((row.path.clone(), self.rename_text.clone(), true)); // 构造有值选项
                                // 调用 Some
                            } // 块结束
                        } else { // 否则分支
                            // 语句
                            let resp = ui.add( // 绑定变量 resp
                                // 变量 resp
                                egui::Button::new( // 字段/参数 egui
                                    // 调用 new
                                    RichText::new(&row.name).color(text_primary()).size(13.0), // 字段 RichText
                                ) // 块结束
                                .frame(false), // 语句
                            ); // 块结束
                            if resp.clicked() && !row.is_folder { // 条件判断
                                // 条件分支
                                clicked = Some(row.path.clone()); // 语句
                            } // 块结束
                            if resp.double_clicked() { // 条件判断
                                // 条件分支
                                start_rename = // 语句
                                    Some((row.path.clone(), row.name.clone(), false)); // 构造有值选项
                                // 调用 Some
                            } // 块结束
                        } // 块结束
                        if !row.is_folder { // 条件判断
                            // 条件分支
                            if ui.small_button("↑").clicked() { // 条件判断
                                // 条件分支
                                up = Some(row.path.clone()); // 语句
                            } // 块结束
                            if ui.small_button("↓").clicked() { // 条件判断
                                // 条件分支
                                down = Some(row.path.clone()); // 语句
                            } // 块结束
                            if ui.small_button("复制").clicked() { // 条件判断
                                // 条件分支
                                dup = Some(row.path.clone()); // 语句
                            } // 块结束
                        } // 块结束
                        if ui.small_button("重命名").clicked() { // 条件判断
                            // 条件分支
                            start_rename = Some((row.path.clone(), row.name.clone(), false)); // 赋值 start_rename
                            // 语句
                        } // 块结束
                        if ui // 条件分支
                            .add( // 调用方法 add
                                // 语句
                                egui::Button::new( // 字段/参数 egui
                                    // 调用 new
                                    RichText::new("×").color(text_secondary()).size(12.0), // 字段 RichText
                                ) // 块结束
                                .frame(false), // 语句
                            ) // 块结束
                            .clicked() // 调用方法 clicked
                        // 语句
                        { // 开始代码块
                            // 语句
                            del = Some((row.path.clone(), row.name.clone())); // 语句
                        } // 块结束
                    }); // 语句
                    ui.add_space(1.0); // 语句
                } // 块结束
            }); // 语句
                // ---- 应用树操作 ----
        if let Some((p, name)) = del { // 模式匹配条件分支
            // 条件分支
            self.pending_delete = Some(PendingDelete::TreeItem { path: p, name }); // 赋值 self.pending_delete
            // 语句
        } // 块结束
        if let Some(p) = dup { // 模式匹配条件分支
            // 条件分支
            self.duplicate_item(&p); // 语句
        } // 块结束
        if let Some(p) = up { // 模式匹配条件分支
            // 条件分支
            self.move_item(&p, true); // 语句
        } // 块结束
        if let Some(p) = down { // 模式匹配条件分支
            // 条件分支
            self.move_item(&p, false); // 语句
        } // 块结束
        if let Some((p, name, commit)) = start_rename { // 模式匹配条件分支
            // 条件分支
            if commit { // 条件判断
                // 条件分支
                if let Some(c) = self.tree.as_mut() { // 模式匹配条件分支
                    // 条件分支
                    if let Some(it) = item_at_mut(&mut c.item, &p) { // 模式匹配条件分支
                        // 条件分支
                        let nn = self.rename_text.trim().to_string(); // 变量 nn
                        if !nn.is_empty() { // 条件判断
                            // 条件分支
                            it.name = nn; // 语句
                        } // 块结束
                    } // 块结束
                } // 块结束
                self.rename_path = None; // 语句
                self.push_action(GuiAction::SaveTree); // 语句
            } else { // 否则分支
                // 语句
                self.rename_path = Some(p); // 语句
                self.rename_text = name; // 语句
            } // 块结束
        } // 块结束
        if do_new_folder { // 条件判断
            // 条件分支
            let name = if self.folder_name.trim().is_empty() { // 绑定变量 name
                // 变量 name
                "新建文件夹".to_string() // 语句
            } else { // 否则分支
                // 语句
                self.folder_name.trim().to_string() // 语句
            }; // 块结束
            if let Some(c) = self.tree.as_mut() { // 模式匹配条件分支
                // 条件分支
                c.item.push(Item { // 执行语句
                    // 语句
                    name,                   // 语句
                    item: Some(Vec::new()), // 字段 item
                    ..Default::default()    // 语句
                }); // 语句
            } // 块结束
            self.folder_name.clear(); // 语句
            self.push_action(GuiAction::SaveTree); // 语句
        } // 块结束
        if let Some(p) = clicked { // 模式匹配条件分支
            // 条件分支
            if let Some(it) = self.tree.as_ref().and_then(|c| item_at(&c.item, &p)) { // 模式匹配条件分支
                // 条件分支
                if let Some(req) = &it.request { // 模式匹配条件分支
                    // 条件分支
                    let leaf = it.name.rsplit('/').next().unwrap_or(&it.name).to_string(); // 变量 leaf
                    if let Some(idx) = self.requests.iter().position(|(n, r, _)| { // 模式匹配条件分支
                        // 条件分支
                        n.ends_with(&leaf) // 语句
                            && r.method == req.method // 语句
                            && r.url.raw == req.url.raw // 语句
                    }) { // 执行语句
                        // 语句
                        self.apply_request_to_active(idx); // 语句
                        self.tabs[self.active].item_path = Some(p.clone()); // 语句
                    } // 块结束
                } // 块结束
            } // 块结束
        } // 块结束
    } // 块结束

    pub(crate) fn duplicate_item(&mut self, path: &[usize]) { // 定义公开函数 duplicate_item
        // 函数 duplicate_item
        let Some(c) = self.tree.as_mut() else { return }; // 变量 Some
        let Some(src) = item_at(&c.item, path).cloned() else { // 绑定变量 Some
            // 变量 Some
            return; // 返回
        }; // 块结束
        let mut clone = src; // 变量 clone
        clone.name = format!("{} 副本", clone.name); // 语句
        let idx = *path.last().unwrap_or(&0); // 变量 idx
        let parent = &path[..path.len().saturating_sub(1)]; // 变量 parent
        if parent.is_empty() { // 条件判断
            // 条件分支
            c.item.insert((idx + 1).min(c.item.len()), clone); // 语句
        } else if let Some(pi) = item_at_mut(&mut c.item, parent) { // 否则若满足条件
            // 条件分支
            if let Some(children) = pi.item.as_mut() { // 模式匹配条件分支
                // 条件分支
                children.insert((idx + 1).min(children.len()), clone); // 语句
            } // 块结束
        } // 块结束
        self.push_action(GuiAction::SaveTree); // 语句
    } // 块结束
    pub(crate) fn move_item(&mut self, path: &[usize], up: bool) { // 定义公开函数 move_item
        // 函数 move_item
        if path.is_empty() { // 条件判断
            // 条件分支
            return; // 返回
        } // 块结束
        let idx = path[path.len() - 1]; // 变量 idx
        let parent = &path[..path.len() - 1]; // 变量 parent
        { // 开始代码块
            // 语句
            let Some(c) = self.tree.as_mut() else { return }; // 变量 Some
            let siblings: &mut Vec<Item> = if parent.is_empty() { // 绑定变量 siblings
                // 变量 siblings
                &mut c.item // 语句
            } else if let Some(pi) = item_at_mut(&mut c.item, parent) { // 否则若满足条件
                // 条件分支
                match pi.item.as_mut() { // 模式匹配分支
                    // 分支匹配
                    Some(v) => v,   // 匹配分支
                    None => return, // 匹配分支
                } // 块结束
            } else { // 否则分支
                // 语句
                return; // 返回
            }; // 块结束
            if up { // 条件判断
                // 条件分支
                if idx > 0 { // 条件判断
                    // 条件分支
                    siblings.swap(idx, idx - 1); // 语句
                } // 块结束
            } else if idx + 1 < siblings.len() { // 否则若满足条件
                // 条件分支
                siblings.swap(idx, idx + 1); // 语句
            } // 块结束
        } // 块结束
        self.push_action(GuiAction::SaveTree); // 语句
    } // 块结束
    /// 当前标签对应集合项的已保存示例响应。
    pub(crate) fn examples_for_active(&self) -> Vec<ResponseExample> { // 定义公开函数 examples_for_active
        // 函数 examples_for_active
        let Some(p) = self.tabs[self.active].item_path.as_ref() else { // 绑定变量 Some
            // 变量 Some
            return Vec::new(); // 返回
        }; // 块结束
        self.tree // 语句
            .as_ref() // 语句
            .and_then(|c| item_at(&c.item, p)) // 语句
            .map(|it| it.response.clone()) // 语句
            .unwrap_or_default() // 语句
    } // 块结束
    pub(crate) fn save_example(&mut self) { // 定义公开函数 save_example
        // 函数 save_example
        let active = self.active; // 变量 active
        let (path, resp) = { // 解构绑定变量
            // 调用 let
            let t = &self.tabs[active]; // 变量 t
            (t.item_path.clone(), t.response.clone()) // 语句
        }; // 块结束
        let Some(path) = path else { // 绑定变量 Some
            // 变量 Some
            self.message = "请先从左侧集合树打开此请求，再保存示例".into(); // 语句
            return; // 返回
        }; // 块结束
        let Some(r) = resp else { // 绑定变量 Some
            // 变量 Some
            self.message = "暂无响应可保存为示例".into(); // 语句
            return; // 返回
        }; // 块结束
        let ex = ResponseExample { // 绑定变量 ex
            // 变量 ex
            name: format!("示例 {}", chrono::Local::now().format("%H:%M:%S")), // 字段 name
            original_request: None,         // 字段 original_request
            status: Some(r.status.clone()), // 字段 status
            code: Some(r.code),             // 字段 code
            header: r // 语句
                .headers // 语句
                .iter() // 语句
                .map(|(k, v)| Header { // 映射转换值
                    // 语句
                    key: k.clone(),       // 字段 key
                    value: v.clone(),     // 字段 value
                    ..Default::default()  // 语句
                }) // 语句
                .collect(), // 语句
            body: Some(r.body.clone()),     // 字段 body
            preview_language: None,         // 字段 preview_language
        }; // 块结束
        if let Some(c) = self.tree.as_mut() { // 模式匹配条件分支
            // 条件分支
            if let Some(it) = item_at_mut(&mut c.item, &path) { // 模式匹配条件分支
                // 条件分支
                it.response.push(ex); // 语句
            } // 块结束
        } // 块结束
        self.push_action(GuiAction::SaveTree); // 语句
    } // 块结束

    pub(crate) fn ui_side_env(&mut self, ui: &mut egui::Ui) { // 定义公开函数 ui_side_env
        // 函数 ui_side_env
        section_title(ui, "环境变量"); // 调用 section_title
        ui.add_space(2.0); // 语句
        ui.label( // 执行语句
            // 语句
            RichText::new("可编辑并保存当前环境") // 调用 new
                .color(text_secondary()) // 语句
                .size(11.0), // 语句
        ); // 块结束
        let cur_stem = self // 绑定变量 cur_stem
            .env_files // 调用方法 env_files
            .get(self.env_sel) // 调用方法 get
            .map(file_name) // 映射转换值
            .unwrap_or_default(); // 变量 cur_stem
        let cur = if cur_stem.is_empty() { // 绑定变量 cur
            // 变量 cur
            "（无环境）".to_string() // 语句
        } else { // 否则分支
            // 语句
            cur_stem.clone() // 语句
        }; // 块结束
        egui::ComboBox::from_id_salt("env_side") // 调用 from_id_salt
            .width(ui.available_width()) // 语句
            .selected_text(cur) // 语句
            .show_ui(ui, |ui| { // 调用方法 show_ui
                // 语句
                for i in 0..self.env_files.len() { // 遍历循环
                    // 循环
                    ui.selectable_value(&mut self.env_sel, i, file_name(&self.env_files[i])); // 执行语句
                    // 语句
                } // 块结束
            }); // 语句
        if self.env_loaded_for != cur_stem { // 条件判断
            self.push_action(GuiAction::SaveEnv); // 调用 push_action
        } // 块结束
    } // 块结束
    pub(crate) fn ui_side_globals(&mut self, ui: &mut egui::Ui) { // 定义公开函数 ui_side_globals
        // 函数 ui_side_globals
        section_title(ui, "全局变量"); // 调用 section_title
        ui.add_space(2.0); // 语句
        ui.label( // 执行语句
            // 语句
            RichText::new("全局变量对所有集合/请求生效（优先级最低，可被环境/集合变量覆盖）") // 调用 new
                .color(text_secondary()) // 语句
                .size(11.0), // 语句
        ); // 块结束
        if !self.globals_loaded { // 条件判断
            self.push_action(GuiAction::LoadGlobals); // 调用 push_action
            self.globals_loaded = true; // 赋值 self.globals_loaded
        } // 结束代码块
        ui.add_space(6.0); // 语句
        let mut remove: Option<usize> = None; // 变量 remove
        egui::ScrollArea::vertical() // 调用 vertical
            .id_salt("globalsedit") // 语句
            .auto_shrink([false, false]) // 语句
            .max_height(320.0) // 语句
            .show(ui, |ui| { // 调用方法 show
                // 语句
                // 键、值两个输入框各占左侧栏宽度的一半（用 columns(2) 二等分）。
                const ROW_H: f32 = 22.0; // 常量 ROW_H
                for (i, (k, v)) in self.globals_edit.iter_mut().enumerate() { // 遍历循环
                    // 循环
                    ui.horizontal(|ui| { // 执行语句
                        // 语句
                        let rem = (ui.available_width() - 26.0).max(120.0); // 变量 rem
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
                                        egui::TextEdit::singleline(k).hint_text("键"), // 字段 egui
                                    ); // 块结束
                                    let w1 = cols[1].available_width(); // 变量 w1
                                    cols[1].add_sized( // 执行语句
                                        // 语句
                                        [w1, ROW_H], // 语句
                                        egui::TextEdit::singleline(v).hint_text("值"), // 字段 egui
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
            }); // 语句
        if let Some(i) = remove { // 模式匹配条件分支
            // 条件分支
            let key = self // 绑定变量 key
                .globals_edit // 调用方法 globals_edit
                .get(i) // 调用方法 get
                .map(|(k, _)| k.clone()) // 映射转换值
                .unwrap_or_default(); // 变量 key
            self.pending_delete = Some(PendingDelete::GlobalVar { idx: i, key }); // 赋值 self.pending_delete
            // 语句
        } // 块结束
        if ui // 条件分支
            .add( // 调用方法 add
                // 语句
                egui::Button::new(RichText::new("＋ 添加变量").color(brand())).fill(brand_soft()), // 字段 egui
            ) // 块结束
            .clicked() // 调用方法 clicked
        // 语句
        { // 开始代码块
            // 语句
            self.globals_edit.push((String::new(), String::new())); // 语句
        } // 块结束
        ui.horizontal_wrapped(|ui| { // 执行语句
            // 语句
            if ui // 条件分支
                .add( // 调用方法 add
                    // 语句
                    egui::Button::new( // 字段/参数 egui
                        // 调用 new
                        RichText::new("保存全局变量").color(Color32::WHITE).strong(), // 字段 RichText
                    ) // 块结束
                    .fill(brand()) // 语句
                    .rounding(Rounding::same(6.0)), // 语句
                ) // 块结束
                .clicked() // 调用方法 clicked
            // 语句
            { // 开始代码块
                // 语句
                self.push_action(GuiAction::SaveGlobals); // 调用 push_action
            } // 块结束
            if ui // 条件分支
                .add( // 调用方法 add
                    // 语句
                    egui::Button::new(RichText::new("重新加载").color(text_secondary())) // 调用 new
                        .frame(false), // 语句
                ) // 块结束
                .clicked() // 调用方法 clicked
            // 语句
            { // 开始代码块
                // 语句
                self.globals_loaded = false; // 语句
            } // 块结束
        }); // 语句
    } // 块结束
    pub(crate) fn ui_side_history(&mut self, ui: &mut egui::Ui) { // 定义公开函数 ui_side_history
        // 函数 ui_side_history
        section_title(ui, "最近请求"); // 调用 section_title
        ui.add_space(4.0); // 语句
        egui::Frame::none() // 调用 none
            .fill(mix(bg_side(), text_primary(), 0.05)) // 语句
            .rounding(Rounding::same(R_MD)) // 语句
            .inner_margin(egui::Margin::symmetric(10.0, 5.0)) // 语句
            .show(ui, |ui| { // 调用方法 show
                // 语句
                ui.add( // 执行语句
                    // 语句
                    egui::TextEdit::singleline(&mut self.hist_search) // 调用 singleline
                        .frame(false) // 语句
                        .hint_text("搜索历史（URL / 方法）…") // 语句
                        .desired_width(f32::INFINITY), // 语句
                ); // 块结束
            }); // 语句
        ui.add_space(6.0); // 语句
        let q = self.hist_search.to_lowercase(); // 变量 q
        egui::ScrollArea::vertical() // 调用 vertical
            .id_salt("hist") // 语句
            .auto_shrink([false, false]) // 语句
            .show(ui, |ui| { // 调用方法 show
                // 语句
                if self.history.is_empty() { // 条件判断
                    // 条件分支
                    ui.label( // 执行语句
                        RichText::new("（暂无历史）") // 执行语句
                            .color(text_secondary()) // 调用方法 color
                            .size(12.0), // 调用方法 size
                    ); // 语句
                } // 块结束
                let mut replay: Option<(String, String)> = None; // 变量 replay
                let mut save_as: Option<(String, String)> = None; // 变量 save_as
                for h in self.history.iter().rev().take(200) { // 遍历循环
                    // 循环
                    if !q.is_empty() // 条件分支
                        && !h.url.to_lowercase().contains(&q) // 语句
                        && !h.method.to_lowercase().contains(&q) // 执行语句
                    // 语句
                    { // 开始代码块
                        // 语句
                        continue; // 语句
                    } // 块结束
                    let code: u16 = h.status; // 变量 code
                    let (hit, save) = ui // 调用 let
                        .horizontal(|ui| { // 调用方法 horizontal
                            // 语句
                            ui.label( // 执行语句
                                // 语句
                                RichText::new(&h.method) // 调用 new
                                    .color(method_color(&h.method)) // 语句
                                    .strong() // 语句
                                    .size(11.0), // 语句
                            ); // 块结束
                            let b = ui.add( // 绑定变量 b
                                // 变量 b
                                egui::Button::new( // 字段/参数 egui
                                    // 调用 new
                                    RichText::new(&h.url).color(text_primary()).size(12.0), // 字段 RichText
                                ) // 块结束
                                .frame(false), // 语句
                            ); // 块结束
                            ui.label( // 执行语句
                                // 语句
                                RichText::new(code.to_string()) // 调用 new
                                    .color(status_color(code)) // 语句
                                    .size(11.0), // 语句
                            ); // 块结束
                            let s = ui.small_button("存为请求").clicked(); // 变量 s
                            (b.clicked(), s) // 语句
                        }) // 语句
                        .inner; // 语句
                    if hit { // 条件判断
                        // 条件分支
                        replay = Some((h.method.clone(), h.url.clone())); // 语句
                    } // 块结束
                    if save { // 条件判断
                        // 条件分支
                        save_as = Some((h.method.clone(), h.url.clone())); // 语句
                    } // 块结束
                } // 块结束
                if let Some((m, u)) = replay { // 模式匹配条件分支
                    // 条件分支
                    let tab = &mut self.tabs[self.active]; // 变量 tab
                    tab.method = m; // 语句
                    tab.url = u; // 语句
                    tab.params = parse_query(&tab.url); // 语句
                    tab.path_rows = detect_path_vars(&tab.url); // 语句
                    tab.hash.clear(); // 语句
                    self.message = "已从历史载入请求".into(); // 语句
                } // 块结束
                if let Some((m, u)) = save_as { // 模式匹配条件分支
                    // 条件分支
                    { // 开始代码块
                        // 语句
                        let tab = &mut self.tabs[self.active]; // 变量 tab
                        tab.method = m; // 语句
                        tab.url = u; // 语句
                        tab.params = parse_query(&tab.url); // 语句
                        tab.path_rows = detect_path_vars(&tab.url); // 语句
                        tab.hash.clear(); // 语句
                    } // 块结束
                    self.push_action(GuiAction::SaveActive); // 语句
                } // 块结束
            }); // 语句
    } // 块结束
    pub(crate) fn ui_side_console(&mut self, ui: &mut egui::Ui) { // 定义公开函数 ui_side_console
        // 函数 ui_side_console
        section_title(ui, "控制台"); // 调用 section_title
        ui.add_space(6.0); // 语句
        ui.horizontal_wrapped(|ui| { // 执行语句
            // 语句
            if ui.button("清空").clicked() { // 条件判断
                // 条件分支
                self.console.clear(); // 语句
            } // 块结束
            if ui.button("复制全部").clicked() { // 条件判断
                // 条件分支
                let text = self.console.join("\n"); // 变量 text
                ui.output_mut(|o| o.copied_text = text); // 语句
            } // 块结束
            ui.label( // 执行语句
                // 语句
                RichText::new(format!("{} 条", self.console.len())) // 调用 new
                    .color(text_secondary()) // 语句
                    .size(11.0), // 语句
            ); // 块结束
        }); // 语句
        ui.add_space(6.0); // 语句
        egui::ScrollArea::vertical() // 调用 vertical
            .id_salt("consolelog") // 语句
            .auto_shrink([false, false]) // 语句
            .show(ui, |ui| { // 调用方法 show
                // 语句
                if self.console.is_empty() { // 条件判断
                    // 条件分支
                    ui.label( // 执行语句
                        // 语句
                        RichText::new("暂无日志。发送请求后这里会显示请求 / 响应 / 脚本测试日志。") // 调用 new
                            .color(text_secondary()) // 语句
                            .size(11.0), // 语句
                    ); // 块结束
                } // 块结束
                for line in &self.console { // 遍历循环
                    // 循环
                    ui.label(RichText::new(line).monospace().size(11.0)); // 语句
                } // 块结束
            }); // 语句
    } // 块结束

} // 结束代码块
