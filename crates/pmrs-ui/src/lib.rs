//! Pure egui UI panels and state for pmrs-gui.（中文说明：状态）
//! Depends only on `egui`, `base64`, `chrono`, `serde_json`, and `pmrs-domain`（中文说明）
//! (zero network, scripting, infra, eframe, or clap dependencies).（中文说明：帧）

pub mod realtime_tabs; // 声明子模块 realtime_tabs
pub mod request_editor; // 声明子模块 request_editor
pub mod response_viewer; // 声明子模块 response_viewer
pub mod sidebar; // 声明子模块 sidebar
pub mod state; // 声明子模块 state
pub mod theme; // 声明子模块 theme

pub use state::{ // 引入模块 state::
    collect_inherited, file_name, flatten, raw_lang_label, value_str, GuiAction, GuiApp, HeaderRow, // 执行语句
    KVRow, PendingDelete, Tab, // 构造或分支 KVRow
}; // 结束代码块
pub use theme::{ // 引入模块 theme::
    apply_theme, bg_side, current_theme_idx, install_fonts, install_style, parse_hex_color, // 执行语句
    set_accent_override, set_follow_system, set_theme_idx, // 执行语句
}; // 结束代码块
