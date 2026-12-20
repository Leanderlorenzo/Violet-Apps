#![allow(dead_code)]
mod audio;
mod controls;
mod game;
mod math;
mod navigation;
#[cfg(all(not(test), not(target_arch = "wasm32")))]
mod phone;
mod render;
#[cfg(target_arch = "wasm32")]
mod web;
mod world;
#[cfg(all(not(test), not(target_arch = "wasm32")))]
fn main() {
    phone::run()
}
#[cfg(test)]
mod tests;
