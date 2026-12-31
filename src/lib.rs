//! postman-rs 核心库入口，采用 DDD 四层架构：
//! `interfaces` -> `application` -> `domain` <- `infrastructure`

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod interfaces;

pub use domain::model::*;
