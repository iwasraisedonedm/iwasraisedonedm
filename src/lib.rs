pub mod model;
pub mod modules;
pub mod svg;
pub mod theme;
pub mod ui;

#[cfg(target_arch = "wasm32")]
mod worker;
