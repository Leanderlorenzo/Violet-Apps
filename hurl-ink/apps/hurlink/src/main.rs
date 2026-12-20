//! Dead Air. The phone and offline build share the same clock, world and rasterizer.
mod actors;
mod audio;
mod controls;
mod effects;
mod game;
mod material;
mod math;
mod navigation;
#[cfg(all(not(test), not(target_arch = "wasm32")))]
mod phone;
mod render;
mod world;
#[cfg(all(not(test), not(target_arch = "wasm32")))]
fn main() {
    phone::run()
}
#[cfg(test)]
mod tests;
#[cfg(target_arch = "wasm32")]
mod web;

mod light;

mod figure;
