#![cfg(any(test, target_arch = "wasm32"))]
mod catalog;
#[cfg(target_arch = "wasm32")]
mod cloud;
mod feedback;
mod index;
mod server;
#[cfg(test)]
mod tests;
