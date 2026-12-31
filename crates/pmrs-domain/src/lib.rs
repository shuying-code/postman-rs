//! Pure domain models, DTOs, variable resolution engine, and code generation.（中文说明：模型）
//! Zero network or GUI dependencies.（中文说明）

pub mod codegen; // 声明子模块 codegen
pub mod dto; // 声明子模块 dto
pub mod model; // 声明子模块 model
pub mod variables; // 声明子模块 variables

pub use dto::*; // 引入模块 dto::*
pub use model::*; // 引入模块 model::*
