//! Pure domain models, DTOs, variable resolution engine, and code generation.
//! Zero network or GUI dependencies.

pub mod codegen;
pub mod dto;
pub mod model;
pub mod variables;

pub use dto::*;
pub use model::*;
