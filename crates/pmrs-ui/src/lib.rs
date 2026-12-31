//! Pure egui UI panels and state for pmrs-gui.
//! Depends only on `egui`, `base64`, `chrono`, `serde_json`, and `pmrs-domain`
//! (zero network, scripting, infra, eframe, or clap dependencies).

pub mod realtime_tabs;
pub mod request_editor;
pub mod response_viewer;
pub mod sidebar;
pub mod state;
pub mod theme;

pub use state::{
    collect_inherited, file_name, flatten, raw_lang_label, value_str, GuiAction, GuiApp, HeaderRow,
    KVRow, PendingDelete, Tab,
};
pub use theme::{
    apply_theme, bg_side, current_theme_idx, install_fonts, install_style, parse_hex_color,
    set_accent_override, set_follow_system, set_theme_idx,
};
