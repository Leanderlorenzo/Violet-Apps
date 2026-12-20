mod acting;
mod action;
mod arsenal;
mod basin;
mod bench;
mod book;
mod boots;
mod broadsheet;
mod brush;
mod camp;
mod carmine;
mod cast;
mod cinder;
mod dirt;
mod dusk;
mod etching;
mod fall;
#[cfg(feature = "proof")]
mod folio;
mod game;
mod graphite;
mod homestead;
mod horse;
mod hunger;
mod india;
mod ink;
mod land;
mod monument;
#[cfg(all(target_os = "macos", feature = "proof"))]
mod motion;
mod perch;
mod plant;
#[cfg(all(target_os = "macos", feature = "proof"))]
mod plates;
mod posse;
mod prairie;
#[cfg(all(target_os = "macos", feature = "proof"))]
mod proof;
mod props;
mod pulse;
mod range;
mod revenant;
#[cfg(any(test, all(target_os = "macos", feature = "proof")))]
mod rider;
mod rig;
mod shade;
mod sound;
mod stop;
mod stride;
#[cfg(test)]
mod tests;
mod trail;
mod tread;
mod ui;
mod world;
use book::Save;
#[cfg(target_os = "macos")]
use game::Key;
use game::{Game, Scene};
use range::V;
use sound::Radio;
use std::{
    path::PathBuf,
    time::{Instant, SystemTime, UNIX_EPOCH},
};
use ui::Page;
use violet::Canvas;
struct App {
    game: Game,
    page: Page,
    radio: Radio,
    file: PathBuf,
    last: Instant,
    active: bool,
}
fn read(file: &std::path::Path) -> Option<Save> {
    Save::decode(&std::fs::read_to_string(file).ok()?)
}
fn persist(file: &std::path::Path, s: &Save) -> std::io::Result<()> {
    use std::io::Write;
    let data = s.encode();
    // Keep the last complete checkpoint in case a write is interrupted.
    if let Some(prev) = read(file) {
        let _ = std::fs::write(file.with_extension("bak"), prev.encode());
    }
    let mut f = std::fs::File::create(file)?;
    f.write_all(data.as_bytes())?;
    f.flush()?;
    Ok(())
}
impl App {
    fn new(file: PathBuf) -> Self {
        let save = read(&file)
            .or_else(|| read(&file.with_extension("bak")))
            .unwrap_or_default();
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u32;
        Self {
            game: Game::new(save, seed),
            page: Page::new(),
            radio: Radio::start(),
            file,
            last: Instant::now(),
            active: true,
        }
    }
    fn focus(&mut self, on: bool) {
        self.active = on;
        if !on {
            self.game.blur();
            self.radio.set(0);
            self.page.release();
            self.flush()
        }
        self.last = Instant::now()
    }
    fn flush(&mut self) {
        if self.game.dirty {
            self.game.error = persist(
                &self.file,
                self.game.original.as_ref().unwrap_or(&self.game.save),
            )
            .is_err();
            self.game.dirty = false;
        }
    }
    fn draw(&mut self, c: &mut Canvas) {
        let now = Instant::now();
        let dt = now.duration_since(self.last).as_secs_f32();
        self.last = now;
        if self.active {
            self.game.update(dt)
        }
        self.flush();
        let g = &mut self.game;
        self.radio.set(
            (g.save.mix << 4)
                | if !g.save.audio || !self.active {
                    0
                } else if g.scene != Scene::Play {
                    1
                } else if g.f.below {
                    5
                } else if (g.f.hero - crate::basin::pin(2).0).len() < 800. {
                    6
                } else if g.f.boss != 0 {
                    3
                } else if g.f.dark() > 0.52 {
                    4
                } else {
                    2
                },
        );
        for cue in g.cues.drain(..) {
            #[cfg(not(target_os = "macos"))]
            if let Some(k) = match cue {
                range::Cue::Tap => Some("press"),
                range::Cue::Damage => Some("warning"),
                range::Cue::Clear => Some("success"),
                _ => None,
            } {
                violet::haptic(k)
            }
            if g.save.audio {
                self.radio.play(cue)
            }
        }
        self.page.draw(c, g);
    }
}
#[cfg(not(target_os = "macos"))]
fn main() -> std::io::Result<()> {
    use std::time::Duration;
    use violet::device::*;
    let mut screen = Screen::open()?;
    let mut c = screen.canvas();
    let events = events()?;
    let mut app = App::new("/data/dead-west".into());
    let mut next = Instant::now();
    loop {
        use std::sync::mpsc::RecvTimeoutError;
        let until_frame = if app.active {
            next.saturating_duration_since(Instant::now())
        } else {
            Duration::from_secs(60)
        };
        let e = match events.recv_timeout(until_frame) {
            Ok(event) => Some(event),
            Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => None,
        };
        let mut touched = false;
        for e in e.into_iter().chain(events.try_iter().take(64)) {
            let v = V(e.x as f32, e.y as f32);
            if e.kind == LIFECYCLE {
                match e.value {
                    FOCUS_GAINED => {
                        app.focus(true);
                        touched = true
                    }
                    FOCUS_LOST => app.focus(false),
                    LOW_MEMORY => app.page.release(),
                    QUIT => {
                        app.flush();
                        return Ok(());
                    }
                    _ => {}
                }
            } else if app.active {
                match e.kind {
                    TOUCH_DOWN => {
                        app.game.down(v);
                        touched = true
                    }
                    TOUCH_MOVE => app.game.drag(v),
                    TOUCH_UP => {
                        app.game.up(v);
                        touched = true
                    }
                    _ => {}
                }
            }
        }
        if !app.active {
            continue;
        }
        if touched || Instant::now() >= next {
            let frame = Instant::now();
            app.draw(&mut c);
            screen.show_all(&c);
            let delay = if app.game.scene == Scene::Play {
                16666
            } else if app.game.age < 0.6
                || app.game.pressed.is_some()
                || app.game.pulse.is_some()
                || app.game.banner.is_some()
                || app.game.flip != 0.
            {
                33333
            } else {
                66666
            };
            next = frame + Duration::from_micros(delay);
        }
    }
    Ok(())
}
#[cfg(target_os = "macos")]
struct Desktop {
    app: App,
    canvas: Canvas,
    held: [bool; 128],
}
#[cfg(target_os = "macos")]
#[no_mangle]
unsafe extern "C" fn moon_event(d: *mut Desktop, k: i32, x: i32, y: i32) {
    let d = &mut *d;
    let app = &mut d.app;
    let g = &mut app.game;
    let v = V(x as f32, y as f32);
    match k {
        1 => g.down(v),
        2 => g.drag(v),
        3 => g.up(v),
        4 | 5 => {
            let n = x as usize;
            if n < 128 {
                d.held[n] = k == 4
            }
            let key = |i: usize, j: usize| if d.held[i] || d.held[j] { 1. } else { 0. };
            if g.scene == Scene::Play {
                g.keys = V(key(2, 124) - key(0, 123), key(1, 125) - key(13, 126))
            }
            if k == 4 {
                let btn = match (x, g.scene) {
                    (53 | 35, Scene::Play) => Some(Key::Pause),
                    (53, Scene::Cover) if g.tab == 2 => None,
                    (53, _) => Some(Key::Back),
                    (15, Scene::Play) => Some(Key::Reload),
                    (4, Scene::Play) => {
                        g.f.saddle();
                        None
                    }
                    (14, Scene::Play) if crate::basin::gate(&g.f).is_some() => {
                        let i = crate::basin::gate(&g.f).unwrap();
                        crate::basin::travel(&mut g.f, i);
                        None
                    }
                    (49 | 36, Scene::Cover) if g.tab == 2 => Some(Key::Ride),
                    (49 | 36, Scene::Guide) => Some(Key::GuideNext),
                    (49 | 36, Scene::Arrival) => Some(Key::Continue),
                    (49 | 36 | 35, Scene::Pause) => Some(Key::Continue),
                    (49 | 36, Scene::Briefing) => Some(Key::Ambush),
                    (49 | 36, Scene::Over) => Some(Key::Start),
                    (123, _) if g.can_cycle() => Some(Key::Left),
                    (124, _) if g.can_cycle() => Some(Key::Right),
                    (18..=20, Scene::Choice) => Some(Key::Pick(n - 18)),
                    (46, _) => Some(Key::Toggle),
                    _ => None,
                };
                if let Some(btn) = btn {
                    g.act(btn)
                }
            }
        }
        6 => {
            d.held.fill(false);
            app.focus(false)
        }
        7 => app.focus(true),
        _ => {}
    }
    app.flush()
}
#[cfg(target_os = "macos")]
#[no_mangle]
unsafe extern "C" fn moon_draw(d: *mut Desktop) -> *const u32 {
    let d = &mut *d;
    d.app.draw(&mut d.canvas);
    d.canvas.px.as_ptr()
}
#[cfg(target_os = "macos")]
fn main() {
    #[cfg(feature = "proof")]
    match std::env::args().nth(1).as_deref() {
        Some("--timings") => {
            proof::timings();
            return;
        }
        Some("--trap") => {
            proof::trap();
            return;
        }
        Some("--studies") => {
            proof::studies();
            return;
        }
        Some("--proof") => {
            proof::preview();
            return;
        }
        Some("--reel") => {
            proof::reel();
            return;
        }
        Some("--icon") => {
            proof::icon();
            return;
        }
        _ => (),
    }
    let mut path = std::env::var_os("HIGHMOONDEADRUN_SAVE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
                .join("Library/Application Support/High Moon Dead Run")
        });
    let _ = std::fs::create_dir_all(&path);
    path.push("highmoon");
    let mut host = Desktop {
        app: App::new(path),
        canvas: Canvas::new(720, 1600),
        held: [false; 128],
    };
    extern "C" {
        fn moon_run(app: *mut std::ffi::c_void);
    }
    unsafe { moon_run((&mut host as *mut Desktop).cast()) }
}
