//! Theme system, palette helpers, typography, and reusable egui visual primitives.
use egui::{Color32, RichText, Rounding, Stroke};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

pub fn current_theme_idx() -> usize {
    THEME.load(Ordering::Relaxed)
}

pub fn set_theme_idx(idx: usize) {
    THEME.store(idx, Ordering::Relaxed);
}

pub fn set_follow_system(v: bool) {
    FOLLOW_SYSTEM.store(v, Ordering::Relaxed);
}

pub fn set_accent_override(v: u32) {
    ACCENT_OVERRIDE.store(v, Ordering::Relaxed);
}

pub(crate) struct Theme {
    // 结构体 Theme
    pub(crate) name: &'static str, // 字段 name
    dark: bool,         // 字段 dark
    app: [u8; 3],       // 应用背景（用于渐变基底）
    panel: [u8; 3],     // 卡片/面板
    side: [u8; 3],      // 侧栏
    border: [u8; 3],    // 描边
    text: [u8; 3],      // 主文字
    text2: [u8; 3],     // 次文字
    accent: [u8; 3],    // 品牌/强调色
} // 块结束
pub(crate) static THEMES: [Theme; 8] = [
    // 常量 THEMES
    Theme {
        // 语句
        name: "Postman 浅色",    // 字段 name
        dark: false,             // 字段 dark
        app: [249, 250, 251],    // 字段 app
        panel: [255, 255, 255],  // 字段 panel
        side: [246, 247, 249],   // 字段 side
        border: [228, 230, 235], // 字段 border
        text: [33, 37, 41],      // 字段 text
        text2: [110, 116, 123],  // 字段 text2
        accent: [255, 108, 55],  // 字段 accent
    }, // 块结束
    Theme {
        // 语句
        name: "Postman 深色",   // 字段 name
        dark: true,             // 字段 dark
        app: [24, 26, 30],      // 字段 app
        panel: [32, 34, 39],    // 字段 panel
        side: [38, 40, 46],     // 字段 side
        border: [60, 63, 72],   // 字段 border
        text: [228, 231, 236],  // 字段 text
        text2: [150, 156, 166], // 字段 text2
        accent: [255, 108, 55], // 字段 accent
    }, // 块结束
    Theme {
        // 语句
        name: "午夜蓝",         // 字段 name
        dark: true,             // 字段 dark
        app: [15, 23, 42],      // 字段 app
        panel: [23, 32, 51],    // 字段 panel
        side: [30, 41, 59],     // 字段 side
        border: [44, 58, 82],   // 字段 border
        text: [226, 232, 240],  // 字段 text
        text2: [148, 163, 184], // 字段 text2
        accent: [59, 130, 246], // 字段 accent
    }, // 块结束
    Theme {
        // 语句
        name: "石墨灰",         // 字段 name
        dark: true,             // 字段 dark
        app: [28, 28, 31],      // 字段 app
        panel: [38, 38, 43],    // 字段 panel
        side: [46, 46, 52],     // 字段 side
        border: [63, 63, 70],   // 字段 border
        text: [229, 229, 231],  // 字段 text
        text2: [161, 161, 170], // 字段 text2
        accent: [245, 158, 11], // 字段 accent
    }, // 块结束
    Theme {
        // 语句
        name: "暖沙（浅）",      // 字段 name
        dark: false,             // 字段 dark
        app: [253, 246, 227],    // 字段 app
        panel: [255, 251, 240],  // 字段 panel
        side: [245, 239, 217],   // 字段 side
        border: [227, 217, 190], // 字段 border
        text: [59, 58, 50],      // 字段 text
        text2: [133, 127, 107],  // 字段 text2
        accent: [203, 75, 22],   // 字段 accent
    }, // 块结束
    Theme {
        // 语句
        name: "森林绿",         // 字段 name
        dark: true,             // 字段 dark
        app: [14, 26, 22],      // 字段 app
        panel: [20, 36, 30],    // 字段 panel
        side: [26, 46, 39],     // 字段 side
        border: [42, 68, 58],   // 字段 border
        text: [227, 240, 234],  // 字段 text
        text2: [147, 179, 166], // 字段 text2
        accent: [34, 197, 94],  // 字段 accent
    }, // 块结束
    Theme {
        // 语句
        name: "樱粉（浅）",      // 字段 name
        dark: false,             // 字段 dark
        app: [255, 245, 247],    // 字段 app
        panel: [255, 255, 255],  // 字段 panel
        side: [251, 237, 240],   // 字段 side
        border: [240, 217, 223], // 字段 border
        text: [58, 42, 48],      // 字段 text
        text2: [138, 107, 116],  // 字段 text2
        accent: [244, 63, 94],   // 字段 accent
    }, // 块结束
    Theme {
        // 语句
        name: "高对比",         // 字段 name
        dark: true,             // 字段 dark
        app: [0, 0, 0],         // 字段 app
        panel: [13, 13, 13],    // 字段 panel
        side: [20, 20, 20],     // 字段 side
        border: [58, 58, 58],   // 字段 border
        text: [255, 255, 255],  // 字段 text
        text2: [200, 200, 200], // 字段 text2
        accent: [255, 108, 55], // 字段 accent
    }, // 块结束
]; // 语句
pub(crate) static THEME: AtomicUsize = AtomicUsize::new(0); // 常量 THEME
/// 是否跟随系统深浅色（true 时按 ctx.system_theme() 选 0=浅 / 1=深）。
pub(crate) static FOLLOW_SYSTEM: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false); // 常量 FOLLOW_SYSTEM
/// 自定义强调色覆盖。0 表示不覆盖；否则低 24 位为 RGB。
pub(crate) static ACCENT_OVERRIDE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0); // 常量 ACCENT_OVERRIDE
pub(crate) fn theme() -> &'static Theme {
    // 函数 theme
    &THEMES[THEME.load(Ordering::Relaxed).min(THEMES.len() - 1)] // 语句
} // 块结束
pub(crate) fn rgb(a: [u8; 3]) -> Color32 {
    // 函数 rgb
    Color32::from_rgb(a[0], a[1], a[2]) // 调用 from_rgb
} // 块结束
pub(crate) fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    // 函数 mix
    let t = t.clamp(0.0, 1.0); // 变量 t
    let f = |x: u8, y: u8| (x as f32 * (1.0 - t) + y as f32 * t).round() as u8; // 变量 f
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b())) // 调用 from_rgb
} // 块结束
pub(crate) fn dark() -> bool {
    // 函数 dark
    theme().dark // 调用 theme
} // 块结束
pub(crate) fn brand() -> Color32 {
    // 函数 brand
    let v = ACCENT_OVERRIDE.load(Ordering::Relaxed); // 变量 v
    if v != 0 {
        // 条件分支
        Color32::from_rgb(
            ((v >> 16) & 0xff) as u8,
            ((v >> 8) & 0xff) as u8,
            (v & 0xff) as u8,
        ) // 调用 from_rgb
    } else {
        // 语句
        rgb(theme().accent) // 调用 rgb
    } // 块结束
} // 块结束
pub(crate) fn brand_soft() -> Color32 {
    // 函数 brand_soft
    if dark() {
        // 条件分支
        mix(brand(), Color32::from_rgb(20, 20, 22), 0.72) // 调用 mix
    } else {
        // 语句
        mix(brand(), Color32::WHITE, 0.86) // 调用 mix
    } // 块结束
} // 块结束
pub(crate) fn send_blue() -> Color32 {
    // 函数 send_blue
    Color32::from_rgb(9, 123, 237) // Postman 发送按钮蓝
} // 块结束
pub(crate) fn bg_app() -> Color32 {
    // 函数 bg_app
    rgb(theme().app) // 调用 rgb
} // 块结束
pub(crate) fn bg_panel() -> Color32 {
    // 函数 bg_panel
    rgb(theme().panel) // 调用 rgb
} // 块结束
pub fn bg_side() -> Color32 {
    // 函数 bg_side
    rgb(theme().side) // 调用 rgb
} // 块结束
pub(crate) fn border() -> Color32 {
    // 函数 border
    rgb(theme().border) // 调用 rgb
} // 块结束
pub(crate) fn text_primary() -> Color32 {
    // 函数 text_primary
    rgb(theme().text) // 调用 rgb
} // 块结束
pub(crate) fn text_secondary() -> Color32 {
    // 函数 text_secondary
    rgb(theme().text2) // 调用 rgb
} // 块结束
pub(crate) fn app_top() -> Color32 {
    // 函数 app_top
    if dark() {
        // 条件分支
        mix(bg_app(), Color32::WHITE, 0.05) // 调用 mix
    } else {
        // 语句
        mix(bg_app(), Color32::WHITE, 0.45) // 调用 mix
    } // 块结束
} // 块结束
pub(crate) fn app_bottom() -> Color32 {
    // 函数 app_bottom
    if dark() {
        // 条件分支
        mix(bg_app(), Color32::BLACK, 0.22) // 调用 mix
    } else {
        // 语句
        mix(bg_app(), Color32::BLACK, 0.05) // 调用 mix
    } // 块结束
} // 块结束
/// 在主内容区绘制纵向渐变背景，营造层次感。
pub(crate) fn paint_app_gradient(ui: &egui::Ui) {
    // 函数 paint_app_gradient
    let rect = ui.max_rect().expand2(egui::vec2(12.0, 10.0)); // 变量 rect
    let mut mesh = egui::Mesh::default(); // 变量 mesh
    mesh.colored_vertex(rect.left_top(), app_top()); // 语句
    mesh.colored_vertex(rect.right_top(), app_top()); // 语句
    mesh.colored_vertex(rect.right_bottom(), app_bottom()); // 语句
    mesh.colored_vertex(rect.left_bottom(), app_bottom()); // 语句
    mesh.add_triangle(0, 1, 2); // 语句
    mesh.add_triangle(0, 2, 3); // 语句
    ui.painter().add(egui::Shape::mesh(mesh)); // 语句
} // 块结束
  // ---------------------------------------------------------------------------
  // 设计系统：统一圆角 / 间距 / 卡片 / 标签 / 分段控件
  // ---------------------------------------------------------------------------
pub(crate) const R_SM: f32 = 6.0; // 常量 R_SM
pub(crate) const R_MD: f32 = 10.0; // 常量 R_MD
pub(crate) const R_LG: f32 = 14.0; // 常量 R_LG

pub(crate) fn card(shadow: bool) -> egui::Frame {
    // 函数 card
    let mut f = egui::Frame::none() // 变量 f
        .fill(bg_panel()) // 语句
        .stroke(Stroke::new(1.0_f32, border())) // 语句
        .rounding(Rounding::same(R_LG)) // 语句
        .inner_margin(egui::Margin::same(14.0)); // 语句
    if shadow {
        // 条件分支
        f = f.shadow(egui::epaint::Shadow {
            // 语句
            offset: egui::vec2(0.0, 4.0), // 字段 offset
            blur: 18.0,                   // 字段 blur
            spread: 0.0,                  // 字段 spread
            color: if dark() {
                // 语句
                Color32::from_black_alpha(90) // 调用 from_black_alpha
            } else {
                // 语句
                Color32::from_black_alpha(22) // 调用 from_black_alpha
            }, // 块结束
        }); // 语句
    } // 块结束
    f // 语句
} // 块结束

pub(crate) fn section_title(ui: &mut egui::Ui, text: &str) {
    // 函数 section_title
    ui.horizontal(|ui| {
        // 语句
        let (r, _) = ui.allocate_exact_size(egui::vec2(3.0, 14.0), egui::Sense::hover()); // 调用 let
        ui.painter().rect_filled(r, Rounding::same(2.0), brand()); // 语句
        ui.add_space(5.0); // 语句
        ui.label(
            RichText::new(text)
                .size(12.5)
                .strong()
                .color(text_primary()),
        ); // 语句
    }); // 语句
} // 块结束

/// 顶部品牌渐变细条
pub(crate) fn top_accent(ui: &mut egui::Ui) {
    // 函数 top_accent
    let w = ui.available_width(); // 变量 w
    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, 3.0), egui::Sense::hover()); // 调用 let
    let a = brand(); // 变量 a
    let b = mix(brand(), bg_panel(), 0.7); // 变量 b
    let mut m = egui::Mesh::default(); // 变量 m
    m.colored_vertex(rect.left_top(), a); // 语句
    m.colored_vertex(rect.right_top(), b); // 语句
    m.colored_vertex(rect.right_bottom(), b); // 语句
    m.colored_vertex(rect.left_bottom(), a); // 语句
    m.add_triangle(0, 1, 2); // 语句
    m.add_triangle(0, 2, 3); // 语句
    ui.painter().add(egui::Shape::mesh(m)); // 语句
    ui.add_space(5.0); // 语句
} // 块结束

/// 下划线风格标签页；返回是否切换
pub(crate) fn underline_tabs(ui: &mut egui::Ui, sel: &mut usize, items: &[&str]) {
    // 函数 underline_tabs
    ui.horizontal(|ui| {
        // 语句
        ui.spacing_mut().item_spacing.x = 4.0; // 语句
        for (i, name) in items.iter().enumerate() {
            // 循环
            let active = *sel == i; // 变量 active
            let color = if active { brand() } else { text_secondary() }; // 变量 color
            let resp = ui.add(
                // 变量 resp
                egui::Button::new(RichText::new(*name).color(color).size(13.5).strong()) // 调用 new
                    .frame(false) // 语句
                    .min_size(egui::vec2(0.0, 30.0)), // 语句
            ); // 块结束
            if active {
                // 条件分支
                let r = resp.rect; // 变量 r
                let y = r.bottom() + 1.0; // 变量 y
                ui.painter().line_segment(
                    // 语句
                    [
                        egui::pos2(r.left() + 3.0, y),
                        egui::pos2(r.right() - 3.0, y),
                    ], // 语句
                    Stroke::new(2.0_f32, brand()), // 字段 Stroke
                ); // 块结束
            } // 块结束
            if resp.clicked() {
                // 条件分支
                *sel = i; // 语句
            } // 块结束
        } // 块结束
    }); // 语句
} // 块结束

/// 分段控件（侧栏顶部四个入口）
pub(crate) fn segmented(ui: &mut egui::Ui, sel: &mut usize, items: &[&str]) {
    // 函数 segmented
    let total_w = ui.available_width(); // 变量 total_w
    egui::Frame::none() // 调用 none
        .fill(mix(bg_side(), text_primary(), 0.06)) // 语句
        .rounding(Rounding::same(R_MD)) // 语句
        .inner_margin(egui::Margin::same(3.0)) // 语句
        .show(ui, |ui| {
            // 语句
            ui.horizontal(|ui| {
                // 语句
                ui.spacing_mut().item_spacing.x = 2.0; // 语句
                let n = items.len() as f32; // 变量 n
                let w = ((total_w - 6.0) / n - 2.0).max(40.0); // 变量 w
                for (i, name) in items.iter().enumerate() {
                    // 循环
                    let active = *sel == i; // 变量 active
                    let (bg, tc) = if active {
                        // 调用 let
                        (brand(), Color32::WHITE) // 语句
                    } else {
                        // 语句
                        (Color32::TRANSPARENT, text_secondary()) // 语句
                    }; // 块结束
                    if ui // 条件分支
                        .add_sized(
                            // 语句
                            [w, 26.0], // 语句
                            egui::Button::new(
                                // 调用 new
                                RichText::new(*name).color(tc).size(12.5).strong(), // 字段 RichText
                            ) // 块结束
                            .fill(bg) // 语句
                            .rounding(Rounding::same(R_SM)), // 语句
                        ) // 块结束
                        .clicked()
                    // 语句
                    {
                        // 语句
                        *sel = i; // 语句
                    } // 块结束
                } // 块结束
            }); // 语句
        }); // 语句
} // 块结束

/// 方法彩色小药丸（GET/POST…）
pub(crate) fn method_pill(ui: &mut egui::Ui, method: &str) {
    // 函数 method_pill
    let c = method_color(method); // 变量 c
    egui::Frame::none() // 调用 none
        .fill(mix(c, bg_panel(), 0.82)) // 语句
        .rounding(Rounding::same(R_SM)) // 语句
        .inner_margin(egui::Margin::symmetric(6.0, 1.0)) // 语句
        .show(ui, |ui| {
            // 语句
            ui.label(
                RichText::new(method.to_uppercase())
                    .color(c)
                    .strong()
                    .size(10.5),
            ); // 语句
        }); // 语句
} // 块结束

pub(crate) fn method_color(m: &str) -> Color32 {
    // 函数 method_color
    match m.to_uppercase().as_str() {
        // 分支匹配
        "GET" => Color32::from_rgb(73, 162, 91),  // 匹配分支
        "POST" => Color32::from_rgb(240, 164, 0), // 匹配分支
        "PUT" => Color32::from_rgb(9, 123, 237),  // 匹配分支
        "PATCH" => Color32::from_rgb(155, 89, 182), // 匹配分支
        "DELETE" => Color32::from_rgb(235, 32, 19), // 匹配分支
        "HEAD" => Color32::from_rgb(135, 119, 217), // 匹配分支
        "OPTIONS" => Color32::from_rgb(255, 160, 0), // 匹配分支
        _ => text_secondary(),                    // 匹配分支
    } // 块结束
} // 块结束
pub(crate) fn status_color(code: u16) -> Color32 {
    // 函数 status_color
    match code {
        // 分支匹配
        200..=299 => Color32::from_rgb(73, 162, 91), // 匹配分支
        300..=399 => Color32::from_rgb(9, 123, 237), // 匹配分支
        400..=499 => Color32::from_rgb(240, 164, 0), // 匹配分支
        _ => Color32::from_rgb(235, 32, 19),         // 匹配分支
    } // 块结束
} // 块结束

pub fn install_style(ctx: &egui::Context) {
    // 函数 install_style
    let mut style = (*ctx.style()).clone(); // 变量 style
    let mut v = egui::Visuals::light(); // 变量 v
    v.dark_mode = dark(); // 语句
    v.panel_fill = bg_panel(); // 语句
    v.window_fill = bg_panel(); // 语句
    v.extreme_bg_color = if dark() {
        // 语句
        mix(bg_panel(), Color32::BLACK, 0.35) // 调用 mix
    } else {
        // 语句
        mix(bg_panel(), Color32::WHITE, 0.5) // 调用 mix
    }; // 块结束
    v.faint_bg_color = mix(bg_panel(), text_primary(), 0.07); // 语句
    v.override_text_color = Some(text_primary()); // 语句
    v.hyperlink_color = brand(); // 语句
    let a = brand(); // 变量 a
    v.selection.bg_fill = Color32::from_rgba_unmultiplied(a.r(), a.g(), a.b(), 60); // 语句
    v.selection.stroke = Stroke::new(1.0_f32, brand()); // 语句
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, border()); // 语句
    v.widgets.noninteractive.rounding = Rounding::same(6.0); // 语句
    v.widgets.noninteractive.weak_bg_fill = mix(bg_panel(), text_primary(), 0.04); // 语句
    v.widgets.inactive.bg_fill = mix(bg_panel(), text_primary(), 0.06); // 语句
    v.widgets.inactive.weak_bg_fill = mix(bg_panel(), text_primary(), 0.09); // 语句
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, border()); // 语句
    v.widgets.inactive.rounding = Rounding::same(6.0); // 语句
    v.widgets.hovered.bg_fill = mix(bg_panel(), text_primary(), 0.11); // 语句
    v.widgets.hovered.weak_bg_fill = mix(bg_panel(), text_primary(), 0.15); // 语句
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, border()); // 语句
    v.widgets.hovered.rounding = Rounding::same(6.0); // 语句
    v.widgets.active.bg_fill = brand_soft(); // 语句
    v.widgets.active.weak_bg_fill = brand_soft(); // 语句
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, brand()); // 语句
    v.widgets.active.rounding = Rounding::same(6.0); // 语句
    v.window_rounding = Rounding::same(8.0); // 语句
    style.visuals = v; // 语句
    style.spacing.item_spacing = egui::vec2(8.0, 7.0); // 语句
    style.spacing.button_padding = egui::vec2(10.0, 5.0); // 语句
    style.spacing.interact_size.y = 26.0; // 语句
    ctx.set_style(style); // 语句
} // 块结束
pub fn apply_theme(ctx: &egui::Context, idx: usize) {
    // 函数 apply_theme
    THEME.store(idx.min(THEMES.len() - 1), Ordering::Relaxed); // 语句
    install_style(ctx); // 调用 install_style
} // 块结束
/// 解析 "RRGGBB" / "#RRGGBB" 为 24 位 RGB 值。
pub fn parse_hex_color(s: &str) -> Option<u32> {
    // 函数 parse_hex_color
    let t = s.trim().trim_start_matches('#'); // 变量 t
    if t.len() != 6 || !t.chars().all(|c| c.is_ascii_hexdigit()) {
        // 条件分支
        return None; // 返回
    } // 块结束
    u32::from_str_radix(t, 16).ok() // 调用 from_str_radix
} // 块结束
pub fn install_fonts(ctx: &egui::Context) {
    // 函数 install_fonts
    let candidates = [
        // 变量 candidates
        "C:\\Windows\\Fonts\\simhei.ttf",           // 语句
        "C:\\Windows\\Fonts\\msyh.ttc",             // 语句
        "C:\\Windows\\Fonts\\simsun.ttc",           // 语句
        "/System/Library/Fonts/PingFang.ttc",       // 语句
        "/System/Library/Fonts/STHeiti Medium.ttc", // 语句
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", // 语句
        "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc", // 语句
    ]; // 语句
    for p in candidates {
        // 循环
        if Path::new(p).exists() {
            // 条件分支
            if let Ok(bytes) = std::fs::read(p) {
                // 条件分支
                let mut fonts = egui::FontDefinitions::default(); // 变量 fonts
                fonts // 语句
                    .font_data // 语句
                    .insert("cjk".to_owned(), egui::FontData::from_owned(bytes)); // 语句
                if let Some(fam) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
                    // 条件分支
                    fam.insert(0, "cjk".to_owned()); // 语句
                } // 块结束
                if let Some(fam) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
                    // 条件分支
                    fam.push("cjk".to_owned()); // 语句
                } // 块结束
                ctx.set_fonts(fonts); // 语句
                return; // 返回
            } // 块结束
        } // 块结束
    } // 块结束
} // 块结束
  // ---------------------------------------------------------------------------
  // 数据模型
  // ---------------------------------------------------------------------------
