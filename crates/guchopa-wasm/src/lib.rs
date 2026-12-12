#![doc = include_str!("../README.md")]

pub mod api;
#[cfg(target_arch = "wasm32")]
mod bindings;
