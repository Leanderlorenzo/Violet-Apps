use crate::{controls::*, game::*, math::*, render::*};
use std::{
    sync::mpsc::RecvTimeoutError,
    time::{Duration, Instant},
};
use violet::{device::*, Screen};

const HEIGHT: usize = 800;
// Violet presents native 720 by 1600 pixels in portrait order.
pub fn run() {
    let mut screen = Screen::open().expect("screen");
    let events = violet::events().expect("input");
    let multi = violet::enable_multitouch();
    let mut canvas = screen.canvas();
    let mut view = View::new(HEIGHT);
    view.density = 2;
    let mut game = Game::new(2);
    let audio = speaker();
    let mut control = Controls::default();
    let mut active = true;
    let mut last = Instant::now();
    let mut wait = Duration::ZERO;
    let mut slots = false;
    let mut contacts = Contacts::default();
    let clock = Instant::now();
    loop {
        match events.recv_timeout(wait) {
            Ok(first) => {
                for e in std::iter::once(first).chain(events.try_iter()) {
                    if e.kind == LIFECYCLE {
                        if e.value == QUIT {
                            return;
                        }
                        if e.focus_gained() {
                            active = true;
                            last = Instant::now()
                        } else if e.value == FOCUS_LOST {
                            active = false;
                            let _ = audio.try_send(None);
                            game.active = false;
                            control = Controls::default();
                            contacts = Contacts::default();
                            slots = false
                        }
                        continue;
                    }
                    if !active {
                        continue;
                    }
                    let pt = v(e.x as f32, e.y as f32) * 0.5;
                    if multi && (MT_DOWN..=MT_UP).contains(&e.kind) {
                        if !slots {
                            slots = true;
                            control = Controls::default();
                            contacts = Contacts::default()
                        }
                        contacts.event(
                            &mut control,
                            clock.elapsed().as_secs_f32(),
                            e.code as i32,
                            (e.kind - MT_DOWN + 1) as i32,
                            pt,
                            HEIGHT as f32,
                        )
                    } else if !slots && (TOUCH_DOWN..=TOUCH_UP).contains(&e.kind) {
                        contacts.event(
                            &mut control,
                            clock.elapsed().as_secs_f32(),
                            -1,
                            e.kind as i32,
                            pt,
                            HEIGHT as f32,
                        )
                    }
                }
            }
            Err(RecvTimeoutError::Disconnected) => return,
            Err(RecvTimeoutError::Timeout) => {}
        }
        if !active {
            wait = Duration::from_millis(450);
            continue;
        }
        let start = Instant::now();
        let dt = (start - last).as_secs_f32().min(0.065);
        last = start;
        contacts.flush(&mut control, clock.elapsed().as_secs_f32(), HEIGHT as f32);
        let input = control.read(&game, dt, HEIGHT as f32);
        let was_braced = game.player.leap.hop && game.player.leap.landed;
        let before = (
            game.player.ammo,
            game.splashes.len(),
            game.fires.len(),
            game.player.hp,
        );
        game.advance(dt, input);
        for &cue in &game.audio.cues {
            let _ = audio.try_send(Some(cue));
        }
        if game.player.hp < before.3 {
            violet::haptic("warning");
        } else if game.fires.len() > before.2 {
            violet::haptic("commit");
        } else if game.splashes.len() > before.1 && game.player.beast {
            violet::haptic("press");
        } else if (!was_braced && game.player.leap.hop && game.player.leap.landed)
            || game.player.ammo < before.0
        {
            violet::haptic("tick");
        } else if game.player.ammo > before.0 {
            violet::haptic("commit");
        }
        view.draw(&game);
        canvas.px.copy_from_slice(&view.pixels);
        screen.show_all(&canvas);
        let delay = if game.active || control.touching() {
            16620
        } else {
            52000
        };
        wait = Duration::from_micros(delay).saturating_sub(start.elapsed());
    }
}

// Violet's default output is interleaved stereo signed 16-bit at 48 kHz.
// Keep opening and writing the device off the simulation thread. Release it
// after the last tail falls silent, and discard queued cues on focus loss.
fn speaker() -> std::sync::mpsc::SyncSender<Option<crate::audio::Cue>> {
    use crate::audio::{mix::Mixer, Cue};
    use std::{fs::File, io::Write, sync::mpsc::sync_channel, thread};
    let (tx, rx) = sync_channel::<Option<Cue>>(64);
    let _ = thread::Builder::new().name("sound".into()).spawn(move || {
        let mut mix = Mixer::new();
        let mut tmp = [0.; 960];
        let mut pcm = [0u8; 1920];
        while let Ok(first) = rx.recv() {
            let Some(first) = first else { continue };
            let Ok(mut out) = File::options().write(true).open("/dev/violet/audio") else {
                continue;
            };
            mix.play(first);
            let mut due = Instant::now();
            while mix.active() {
                while let Ok(cue) = rx.try_recv() {
                    if let Some(c) = cue {
                        mix.play(c)
                    } else {
                        mix.stop()
                    }
                }
                if !mix.active() {
                    break;
                }
                mix.pcm(&mut tmp, &mut pcm);
                if out.write_all(&pcm).is_err() {
                    mix.stop();
                    break;
                }
                due += Duration::from_millis(10);
                let now = Instant::now();
                if due > now {
                    thread::sleep(due - now)
                } else {
                    due = now
                }
            }
        }
    });
    tx
}
