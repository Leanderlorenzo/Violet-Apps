use crate::{controls::*, game::*, math::*, render::*};
struct Browser {
    g: Game,
    v: View,
    c: Controls,
}
std::thread_local! {static SESSION:std::cell::RefCell<Option<Browser>>=const{std::cell::RefCell::new(None)};}
fn with_game<T>(f: impl FnOnce(&mut Browser) -> T) -> T {
    SESSION.with(|cell| f(cell.borrow_mut().as_mut().unwrap()))
}
#[no_mangle]
pub extern "C" fn init(height: usize, level: u8) {
    SESSION.with(|cell| {
        *cell.borrow_mut() = Some(Browser {
            g: {
                let mut game = Game::new((level & 3) % crate::world::MAPS);
                game.player.beast = level & 4 != 0;
                game
            },
            v: View::new(height.clamp(400, 900)),
            c: Controls::default(),
        })
    });
}
#[no_mangle]
pub extern "C" fn resize(height: usize) {
    with_game(|b| {
        b.v.height = height.clamp(400, 900);

        b.c = Controls::default()
    })
}
#[no_mangle]
pub extern "C" fn display_density(rate: usize) {
    with_game(|b| b.v.density = rate.clamp(1, 4));
}
#[no_mangle]
pub extern "C" fn reset(stage: i32) {
    with_game(|b| {
        b.c = Controls::default();
        b.g.restart(if stage < 0 {
            b.g.stage
        } else {
            stage as u8 % crate::world::MAPS
        })
    })
}
#[no_mangle]
pub extern "C" fn contact(id: i32, kind: i32, x: f32, y: f32) {
    with_game(|b| b.c.event(id, kind, v(x, y), b.v.height as f32))
}
// A mouse click while using movement keys bypasses the walking
// pointer. Preserve its exact world position for wall jumps too.
#[no_mangle]
pub extern "C" fn jump_click(x: f32, y: f32) -> i32 {
    with_game(|b| {
        let point = scene_point(&b.g, v(x, y), b.v.height as f32);
        if b.g.player.beast && (b.g.on_wall(point) || b.g.can_redirect()) {
            b.g.queue_jump(point);
            b.g.active = true;
            1
        } else {
            0
        }
    })
}
#[no_mangle]
pub extern "C" fn blur() {
    with_game(|b| {
        b.c = Controls::default();
        b.g.active = false
    })
}
#[no_mangle]
pub extern "C" fn tick(dt: f32, kx: f32, ky: f32, mx: f32, my: f32, flags: i32) -> *const u32 {
    with_game(|b| {
        let keyboard = display_to_world(v(kx, ky));
        if keyboard.len2() > 0.01 {
            b.c = Controls::default();
        }
        let mut i = b.c.read(&b.g, dt, b.v.height as f32);
        let mouse = display_to_world(v(mx, my) - view_center(b.v.height as f32)) + b.g.cam.bias;
        if keyboard.len2() > 0.01 {
            i.walk = keyboard.clamp(1.);
        }
        i.trigger |= flags & 4 != 0;
        let pick = ((flags >> 4) & 15) as u8;
        if pick != 0 {
            i.select = pick;
        }
        if flags & 1 != 0 && mouse.len() > 6. && (i.trigger || b.g.active || keyboard.len2() > 0.01)
        {
            i.aim = mouse.unit()
        }
        b.g.advance(dt, i);
        #[cfg(not(target_arch = "wasm32"))]
        crate::send_audio(&b.g.audio.cues);
        b.v.draw(&b.g);
        // AppKit consumes the native BGRA order directly.
        #[cfg(target_arch = "wasm32")]
        for p in &mut b.v.pixels {
            *p = p.swap_bytes().rotate_right(8) | 0xff000000
        }
        b.v.pixels.as_ptr()
    })
}

#[no_mangle]
pub extern "C" fn at_rest() -> i32 {
    with_game(|b| (!b.g.active && b.g.player.swap == 0.) as i32)
}

#[cfg(target_arch = "wasm32")]
mod sound_api {
    use super::*;
    use crate::audio::{bank, Cue};
    #[no_mangle]
    pub extern "C" fn clip_count() -> usize {
        bank().len()
    }
    #[no_mangle]
    pub extern "C" fn clip_samples(i: usize) -> *const f32 {
        bank()[i].as_ptr()
    }
    #[no_mangle]
    pub extern "C" fn clip_size(i: usize) -> usize {
        bank()[i].len()
    }
    #[no_mangle]
    pub extern "C" fn cue_count() -> usize {
        with_game(|b| b.g.audio.cues.len())
    }
    #[no_mangle]
    pub extern "C" fn cues() -> *const Cue {
        with_game(|b| b.g.audio.cues.as_ptr())
    }
}
