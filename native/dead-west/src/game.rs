//! The menu state machine, one-finger controls and wave checkpoint boundary.
use crate::{book::*, ink::noise, range::*};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Scene {
    Trinkets,
    Growth,
    Seals,
    Discovery,
    Briefing,
    Cover,
    Ranch,
    Guide,
    Store,
    Journal,
    Play,
    Pause,
    Options,
    Abandon,
    Choice,
    Over,
    Arrival,
    Pack,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Panel {
    Main,
    Rack,
    Purchase,
    Fitting,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Key {
    Index(usize),
    Keepsake(usize),
    Trinkets,
    Tab(usize),
    Browse(Panel),
    Inspect(usize),
    Location(usize),
    Trail,

    Studio,
    Noon,
    Midnight,
    Horde,
    GuidePage(usize),
    Growth,
    Rank(usize),
    Seals,
    Seal(u8),
    Mix(u8),
    Paper(u8),
    Spatter(u8),
    PeopleInk(u8),
    Visit,
    Spin,
    Briefing,
    Ambush,
    Ride,
    Roster,
    Choose(u8),
    Deposit,
    Rest,
    Sky(bool),
    Dread,
    Marker(u8),
    Effects(u8),
    Dye(u8),
    Tail(u8),
    Strength(u8),
    Hold(u8),
    Try(usize),
    Start,
    Shop,
    Help,
    Journal,
    Back,
    Toggle,
    Motion,
    Ink(u8),
    Flame(u8),
    Left,
    Right,
    Shelf(usize),
    Buy,
    Part(usize),
    Slot(usize),
    Pause,
    Reload,
    Continue,
    Camp,
    Options,
    Abandon,
    End,
    Pick(usize),
    GuideNext,
    Pack,
    Gear,
    FindRanch,
    Map,
    Pin(i32, i32, u8),
    Atlas,
}
pub struct Button {
    pub origin: V,
    pub size: V,
    pub key: Key,
}
impl Button {
    pub fn inside(&self, p: V) -> bool {
        let d = p - self.origin;
        d.0.abs() < self.size.0 * 0.5 && d.1.abs() < self.size.1 * 0.5
    }
}
pub struct Game {
    pub tab: usize,
    pub panel: Panel,
    pub keepsake: usize,
    pub location: usize,
    pub trail: Option<usize>,
    pub visit: Option<crate::trail::Place>,
    pub roll: u8,
    pub settled: bool,
    pub audition: f32,
    pub save: Save,
    pub original: Option<Save>,
    pub scene: Scene,
    pub f: Fight,
    pub hand: [usize; 3],
    pub t: f32,
    pub age: f32,
    pub sel: usize,
    pub slot: usize,
    pub info: usize,
    pub preview: Option<usize>,
    pub drag_part: Option<(usize, V, V)>,
    pub snap: Option<(usize, V, f32)>,
    pub swipe: Option<V>,
    pub touch: Option<V>,
    pub walk_to: Option<V>,
    pub stick: V,
    pub dragged: bool,
    pub dir: V,
    pub keys: V,
    pub pressed: Option<Key>,
    pub buttons: Vec<Button>,
    pub banner: Option<(&'static str, f32)>,
    pub dirty: bool,
    pub error: bool,
    pub seed: u32,
    pub cues: Vec<Cue>,
    pub carry: f32,
    pub flip: f32,
    pub pulse: Option<(Key, f32)>,
    pub return_to: Scene,
    pub pack_origin: Scene,
    pub bag_page: u8,
    pub lost: u32,
    pub from_help: bool,
    pub night_start: bool,
    pub effects: u8,
    pub ranch: usize,
    pub sheltered: bool,
    pub ranch_lock: bool,
}
impl Game {
    pub fn new(mut save: Save, seed: u32) -> Self {
        save.owned |= (1 << 4) | (1 << 20);
        save.equip = current(save.equip);
        if let Some(ref mut t) = save.ticket {
            if current(t.gun) != t.gun {
                t.gun = 4;
                t.mods = save.load[4];
                t.seal = save.seals[4];
            }
        }
        unlocks(&mut save);
        let mut f = Fight::new(save.fresh(seed));
        f.people_ink = save.people_ink;
        let sel = save.equip;
        Self {
            save,
            original: None,
            scene: Scene::Cover,
            tab: 2,
            panel: Panel::Main,
            keepsake: 0,
            location: 0,
            trail: None,
            visit: None,
            roll: 0,
            settled: false,
            audition: 0.,
            f,
            hand: [0; 3],
            t: 0.,
            age: 0.,
            sel,
            slot: 1,
            preview: None,
            drag_part: None,
            snap: None,
            info: 0,
            swipe: None,
            touch: None,
            walk_to: None,
            dragged: false,
            stick: ZERO,
            dir: ZERO,
            keys: ZERO,
            pressed: None,
            buttons: vec![],
            banner: None,
            dirty: false,
            error: false,
            seed,
            cues: vec![],
            carry: 0.,
            flip: 0.,
            pulse: None,
            return_to: Scene::Cover,
            from_help: false,
            pack_origin: Scene::Pause,
            bag_page: 0,
            lost: 0,
            night_start: false,
            effects: 0,
            ranch: 0,
            sheltered: false,
            ranch_lock: false,
        }
    }
    pub fn message(&mut self, s: &'static str) {
        self.banner = Some((s, 1.2))
    }
    pub fn reset_touch(&mut self) {
        self.pressed = None;
        self.drag_part = None;
        self.swipe = None;
        self.touch = None;
        self.walk_to = None;
        self.dir = ZERO;
        self.keys = ZERO
    }
    pub fn goto(&mut self, s: Scene) {
        if s == Scene::Cover
            && !matches!(
                self.scene,
                Scene::Store
                    | Scene::Journal
                    | Scene::Growth
                    | Scene::Guide
                    | Scene::Options
                    | Scene::Cover
                    | Scene::Briefing
                    | Scene::Trinkets
                    | Scene::Seals
            )
        {
            self.tab = 2
        }
        self.scene = s;
        self.snap = None;
        self.preview = None;
        self.buttons.clear();
        self.reset_touch();
        self.age = 0.;
        self.banner = None;
        self.pulse = None;
        self.carry = 0.;
        self.flip = 0.;
    }
    pub fn hit(&self, p: V) -> Option<Key> {
        // A thumb can cover two adjacent seals. Resolve those by distance,
        // leaving the normal paint order alone for other interactions.
        if self.scene == Scene::Pack && self.bag_page == 2 {
            if let Some(place) = self
                .buttons
                .iter()
                .filter(|b| matches!(b.key, Key::Pin(..)) && b.inside(p))
                .min_by(|a, b| (a.origin - p).len().total_cmp(&(b.origin - p).len()))
            {
                return Some(place.key);
            }
        }
        if self.scene == Scene::Store {
            if p.1 < 366. {
                if let Some(b) = self
                    .buttons
                    .iter()
                    .find(|b| matches!(b.key, Key::Shelf(_)) && b.inside(p))
                {
                    return Some(b.key);
                }
            }
            if let Some(seal) = self
                .buttons
                .iter()
                .filter(|b| matches!(b.key, Key::Slot(_)) && b.inside(p))
                .min_by(|a, b| (a.origin - p).len().total_cmp(&(b.origin - p).len()))
            {
                return Some(seal.key);
            }
        }
        self.buttons
            .iter()
            .rev()
            .find(|k| k.inside(p))
            .map(|b| b.key)
    }
    pub fn can_cycle(&self) -> bool {
        self.scene == Scene::Journal
            || (self.scene == Scene::Store && self.panel == Panel::Main)
            || (self.scene == Scene::Cover && self.tab == 1 && self.save.ticket.is_none())
    }
    pub fn down(&mut self, p: V) {
        if self.scene == Scene::Play {
            self.pressed = None;
            self.dragged = false;
            self.walk_to = None;
            self.touch = Some(p);
            self.stick = p;
            self.dir = ZERO;
            return;
        }
        // Menu controls define their own hit boxes, including the bottom row.
        if self.age < 0.1 && !matches!(self.hit(p), Some(Key::Tab(_))) {
            return;
        }
        self.pressed = self.hit(p);
        if let Some(Key::Try(i)) = self.pressed {
            self.drag_part = Some((i, p, p));
            return;
        }
        if self.can_cycle()
            && p.1 > 176.
            && p.1
                < if self.scene == Scene::Cover {
                    619.
                } else {
                    980.
                }
        {
            self.swipe = Some(p)
        }
    }
    pub fn drag(&mut self, p: V) {
        if let Some((i, start, _)) = self.drag_part {
            self.drag_part = Some((i, start, p));
            return;
        }
        if let Some(start) = self.swipe {
            let v = p - start;
            if v.0.abs() > 98. && v.0.abs() > v.1.abs() * 1.32 {
                self.pressed = None;
                self.swipe = None;
                self.act(if v.0 < 0. { Key::Right } else { Key::Left });
                return;
            }
        }
        if self.touch.is_some() {
            let diff = p - self.stick;
            let len = diff.len();
            if len > 6. {
                self.dragged = true
            }
            if len > 76. {
                self.stick = p - diff.unit() * 76.
            }
            self.dir = diff.unit() * ((len - 6.) / 57.).clamp(0., 1.);
        } else if self.pressed.is_some() && self.hit(p) != self.pressed {
            self.pressed = None
        }
    }
    pub fn up(&mut self, p: V) {
        if let Some((i, start, last)) = self.drag_part.take() {
            self.pressed = None;
            let point = if p == ZERO { last } else { p };
            let tap = (point - start).len() < 20.;
            let drop = crate::bench::accepts(point, self.slot);
            if tap || drop {
                let bit = 1 << i;
                if !tap
                    && self.save.parts & bit != 0
                    && self.save.load[self.sel] & bit == 0
                    && points(switch(self.save.load[self.sel], i)) <= 100
                {
                    self.act(Key::Part(i));
                } else {
                    self.act(Key::Try(i));
                }
                self.snap = Some((i, point, 0.));
            }
            return;
        }
        if self.scene == Scene::Play {
            if let Some(first) = self.touch.take() {
                let tip = if p == ZERO { first } else { p };
                let tap = !self.dragged
                    && (tip - first).len() < 10.
                    && self.dir.len() <= 0.001
                    && (self.stick - first).len() < 1.;
                let y = if cfg!(target_os = "macos") { 58. } else { 104. };
                if tap
                    && (first.1 - y).abs() < 58.
                    && first.0 < (self.f.t.max() as f32 * 54.52 + 39.).min(438.)
                {
                    self.blur();
                } else if tap
                    && self.f.horse_ready()
                    && (first.0 - 360.).abs() < 157.
                    && (first.1 - 1510.).abs() < 58.
                {
                    self.f.saddle();
                } else if tap
                    && (first.0 - 602.).abs() < 100.
                    && (first.1 - y - 132.).abs() < 90.
                    && self.f.done == 0.
                    && self.f.dead == 0.
                {
                    self.pack_origin = Scene::Pause;
                    self.bag_page = 2;
                    self.goto(Scene::Pack);
                } else if tap {
                    if (first.1 - 1372.).abs() < 49.
                        && ((first.0 - 360.).abs() - 156.).abs() < 148.
                        && crate::basin::bar(&self.f)
                    {
                        crate::basin::drink(&mut self.f, first.0 > 360.);
                        return;
                    }
                    if (first - V(360., 1372.)).0.abs() < 209. && (first.1 - 1372.).abs() < 65. {
                        if let Some(i) = crate::basin::gate(&self.f) {
                            crate::basin::travel(&mut self.f, i);
                            return;
                        }
                    }
                    if let Some(j) = self
                        .shelter()
                        .filter(|_| (first.0 - 360.).abs() < 179. && (first.1 - 1372.).abs() < 61.)
                    {
                        self.enter_yard(j)
                    } else {
                        if (first - V(360., 1372.)).0.abs() < 273.
                            && (first.1 - self.visit_y()).abs() < 68.
                            && crate::perch::approach(&self.f).is_some()
                        {
                            self.act(Key::Visit)
                        } else {
                            let offset = crate::dirt::offset(&self.f, self.save.motion);
                            let hero_on_screen = self.f.hero * ZOOM + offset;
                            if (first - hero_on_screen).len() < 70. {
                                self.walk_to = None;
                                self.f.start_reload();
                            } else {
                                self.walk_to = Some((first - offset) * (1. / ZOOM));
                            }
                        }
                    }
                }
            }
            self.dir = ZERO;
            return;
        }

        self.dir = ZERO;
        self.touch = None;
        self.swipe = None;
        if let Some(k) = self.pressed.take() {
            if self.hit(p) == Some(k) || (p.0 == 0. && p.1 == 0.) {
                self.act(k)
            }
        }
    }
    pub fn blur(&mut self) {
        self.reset_touch();
        if self.scene == Scene::Play && self.f.done == 0. && self.f.dead == 0. {
            self.goto(Scene::Pause)
        }
    }
    fn start(&mut self) {
        let again = self.scene == Scene::Over && self.f.t.ambush;
        self.launch(
            again,
            again && self.f.t.noon,
            again && self.f.t.midnight,
            self.scene == Scene::Over && self.f.t.horde,
        );
    }
    fn launch(&mut self, ambush: bool, noon: bool, midnight: bool, horde: bool) {
        self.ranch_lock = false;
        self.sheltered = false;
        self.save.runs = self.save.runs.saturating_add(1);
        self.seed = noise(self.seed ^ self.save.runs ^ self.t.to_bits());
        let mut t = self.save.fresh(self.seed);
        t.ambush = ambush;
        t.noon = noon;
        t.midnight = midnight;
        t.horde = horde;
        if midnight || horde || (self.night_start && !noon) {
            t.clock = 40 * 120
        }
        self.save.ticket = None;
        self.save.choosing = false;
        self.lost = 0;
        self.enter(t);
        if !ambush && !horde {
            if let Some(i) = self.trail {
                self.f.bag.pin = Some(crate::basin::pin(i));
            }
        }
        self.dirty = true;
    }
    fn enter(&mut self, t: Ticket) {
        self.f = Fight::new(t);
        self.f.bag.guns &= STOCK;
        self.f.bag.owned = self.save.owned;
        self.f.bag.fitted = self.save.parts;
        self.f.rider = self.save.rider;
        if self.f.rider == 2 {
            self.f.shield = self.f.shield.saturating_add(1)
        }
        self.f.style = self.save.style;
        self.f.muzzle = self.save.muzzle;
        self.f.marker = self.save.marker;
        self.f.print = self.save.print;
        self.f.spatter = self.save.spatter;
        self.f.people_ink = self.save.people_ink;
        self.f.horror = self.save.horror && !self.f.t.noon;
        self.goto(Scene::Play)
    }
    fn resume(&mut self) {
        if let Some(mut t) = self.save.ticket.take() {
            let choice = self.save.choosing;
            if choice && t.wave % 10 == 0 {
                t.gun = self.save.equip;
                t.mods = self.save.load[t.gun];
                t.seal = self.save.seals[t.gun];
            }
            let stop = std::mem::take(&mut t.stop);
            self.enter(t);
            if let Some(i) = self.trail {
                self.f.bag.pin = Some(crate::basin::pin(i));
            }
            if choice {
                self.f.bag.restore(&stop.opened);
            }
            if !choice && stop.ranch > 0 {
                self.ranch = stop.ranch as usize - 1;
                self.ranch_lock = false;
                let f = &mut self.f;
                f.hero = crate::prairie::RANCH[self.ranch] + V(0., 176.) - crate::plant::BOOTS;
                f.camera = f.hero;
                f.terrain.refresh(f.hero, &f.t, f.ground);
                f.stable();
                f.settle_roots();
                f.shield = stop.shield;
                f.bag.restore(&stop.opened);
                f.pending = stop.left;
                f.frags = stop.count;
                f.spawned = stop.count;
                f.next = 0.37;
                f.hunt.build(f.hero, &f.t, f.ground, true);
                for [kind, breed, id, hp, max, call, injury, pattern] in stop.pack {
                    f.spawn(kind as usize);
                    let e = f.foes.last_mut().unwrap();
                    e.id = id;
                    e.hp = f32::from_bits(hp);
                    e.max = f32::from_bits(max);
                    e.injured = injury as usize;
                    e.brood_call = call as u8;
                    let mounted = pattern & (1 << 31) != 0;
                    e.pattern = pattern & 0x7fffffff;
                    e.outlaw = breed.saturating_sub(4) as u8;
                    if mounted && (1..=3).contains(&e.outlaw) {
                        let mut h = crate::horse::Horse::new(e.p + crate::plant::BOOTS);
                        h.mounted = true;
                        h.high = 1.;
                        e.saddle = Some(h);
                    }
                    if f.t.ambush && e.outlaw == 0 {
                        e.rush = -1.;
                    }
                    e.breed = match breed {
                        1 => Breed::Matron,
                        2 => Breed::Hopper,
                        3 => Breed::Shade,
                        4 => Breed::Weaver,
                        _ => Breed::Common,
                    };
                }
                self.sheltered = true;
                self.goto(Scene::Ranch)
            }
            self.save.choosing = false;
            self.dirty = true;
            if choice {
                if self.f.t.wave % 3 == 0 || self.f.boss > 0 {
                    self.hand = draft(&self.f.t);
                    self.goto(Scene::Choice)
                } else {
                    self.pick(0);
                };
            }
        }
    }
    pub fn can_bank(&self) -> bool {
        self.scene == Scene::Choice && self.f.t.wave % 10 == 0 && self.f.done > 0.
    }
    fn bank(&mut self) {
        if !self.can_bank() {
            return;
        }
        let bag = std::mem::take(&mut self.f.bag);
        let s = &mut self.save;
        s.coins = s.coins.saturating_add(bag.coins);
        s.parts |= bag.parts;
        s.owned |= bag.guns;
        self.f.t.stop.opened = bag.journal();
        s.ticket = Some(self.f.t.clone());
        s.choosing = true;
        s.reward = 0;
        self.dirty = true;
        self.goto(Scene::Cover);
        self.cues.push(Cue::Gift);
        self.message("SADDLEBAG BANKED");
    }
    fn deposit(&mut self, gear: bool) {
        let b = &mut self.f.bag;
        self.save.coins = self.save.coins.saturating_add(std::mem::take(&mut b.coins));
        if gear {
            self.save.parts |= std::mem::take(&mut b.parts);
            self.save.owned |= std::mem::take(&mut b.guns);
            b.owned = self.save.owned;
            b.fitted = self.save.parts;
        }
        self.cues.push(Cue::Gift);
        self.dirty = true;
    }
    fn rest(&mut self) {
        self.deposit(true);
        let f = &self.f;
        let mut t = f.t.clone();
        t.stop = Stop {
            ranch: self.ranch as u8 + 1,
            left: f.pending,
            pack: f
                .foes
                .iter()
                .filter(|e| e.hp > 0.)
                .map(|e| {
                    [
                        e.k as u32,
                        if e.outlaw > 0 {
                            4 + e.outlaw as u32
                        } else {
                            e.breed as u32
                        },
                        e.id,
                        e.hp.to_bits(),
                        e.max.to_bits(),
                        e.brood_call as u32,
                        e.injured as u32,
                        e.pattern | (u32::from(e.saddle.is_some()) << 31),
                    ]
                })
                .collect(),
            count: f.frags,
            shield: f.shield,
            opened: f.bag.journal(),
        };
        self.save.ticket = Some(t);
        self.save.choosing = false;
        self.sheltered = false;
        self.goto(Scene::Cover);
        self.message("RIDE SAVED")
    }
    pub fn shelter(&self) -> Option<usize> {
        if self.f.below {
            return None;
        }
        let f = &self.f;
        if f.dead > 0. || f.done > 0. || f.caught.is_some() {
            return None;
        }
        crate::prairie::pasture(f.hero + crate::plant::BOOTS)
    }
    // In a pasture, keep the existing ranch shortcut and stack the invitation above it.
    pub fn visit_y(&self) -> f32 {
        if self.shelter().is_some() {
            1234.
        } else {
            1372.
        }
    }
    fn enter_yard(&mut self, j: usize) {
        self.ranch = j;
        self.sheltered = true;
        self.goto(Scene::Ranch);
        self.cues.push(Cue::Clear);
    }
    fn ride_out(&mut self) {
        self.sheltered = false;
        self.ranch_lock = true;
        let f = &mut self.f;
        let gun = self.save.equip;
        f.t.gun = gun;
        f.t.mods = self.save.load[gun];
        f.t.seal = self.save.seals[gun];
        f.g = f.t.stat();
        f.bag.owned = self.save.owned;
        f.bag.fitted = self.save.parts;
        f.ammo = f.g.cap;
        f.reload = 0.;
        f.recoil = 0.;
        f.acting = Default::default();
        f.flash_age = 10.;
        f.cool = 0.;
        f.velocity = ZERO;
        f.push = ZERO;
        f.run = 0.;
        self.goto(Scene::Play);
    }
    fn settle(&mut self, won: bool) {
        let s = &mut self.save;
        s.high = s.high.max(self.f.t.score);

        s.total = s.total.saturating_add(self.f.frags);
        if won {
            s.best = s.best.max(self.f.t.wave);
            unlocks(s);
            self.f.bag.owned = s.owned;
            if self.f.boss != 0 {
                s.bosses = s.bosses.saturating_add(1)
            }
            if self.f.t.ambush && self.f.t.wave == 5 {
                self.lost = self.f.bag.coins;
                self.deposit(true);
                self.goto(Scene::Over);
            } else {
                if self.f.t.wave % 3 == 0 || self.f.boss > 0 {
                    self.hand = draft(&self.f.t);
                    self.goto(Scene::Choice)
                } else {
                    self.pick(0);
                }
            }
        } else {
            s.ticket = None;
            s.choosing = false;
            self.lost = self.f.bag.coins;
            self.f.bag = Default::default();
            self.goto(Scene::Over)
        }
        self.dirty = true
    }
    fn pick(&mut self, i: usize) {
        let perk = self.f.t.wave % 3 == 0;
        let card = self.hand[i];
        let mut t = self.f.t.clone();
        if !perk {
            // Carry momentum across an ordinary wave.
        } else if card < 20 || card >= 23 {
            t.pick(card)
        } else {
            let gold = [4, 6, 9][card - 20];
            t.cash += gold;
            self.f.bag.coins += gold
        }
        t.wave += 1;
        t.blackout = std::mem::take(&mut t.curse);
        if perk {
            self.cues.push(Cue::Gift);
        }
        let crossing = self.f.boss != 0;
        let horse = self.f.horse;
        let drift = self.f.aim;
        let momentum = (self.f.velocity, self.f.gait, self.f.run);
        let moving = (self.dir, self.keys, self.touch, self.stick, self.dragged);
        let below = self.f.below;
        let position = if crossing {
            crate::basin::landing(t.wave)
        } else {
            self.f.hero
        };
        let bag = std::mem::take(&mut self.f.bag);
        let stains = std::mem::take(&mut self.f.stains);
        let remains = std::mem::take(&mut self.f.falls);
        self.enter(t);
        if !crossing {
            self.f.falls = remains;
            self.f.stains = stains;
            self.f.below = below;
            self.f.aim = drift;
            if below {
                crate::basin::floor(&mut self.f, true);
            }
            if !perk {
                (self.dir, self.keys, self.touch, self.stick, self.dragged) = moving;
                (self.f.velocity, self.f.gait, self.f.run) = momentum;
            }
        }
        self.f.bag = bag;
        self.f.terrain.refresh(position, &self.f.t, self.f.ground);
        self.f.hero = self.f.terrain.rider(position);
        if !crossing {
            self.f.horse = horse;
        } else if horse.mounted {
            self.f.horse = crate::horse::Horse::new(self.f.hero + crate::plant::BOOTS);
            self.f.horse.energy = horse.energy;
            self.f.horse.spent = horse.spent;
            self.f.horse.high = 1.;
            self.f.horse.mounted = true;
        } else {
            self.f.stable();
        }
        self.f.camera = self.f.hero;
        self.f.settle_roots();
        self.f
            .hunt
            .build(self.f.hero, &self.f.t, self.f.ground, true);
        if crossing {
            self.f.bag.pin = None;
            self.f.bag.focus = 0;
            self.goto(Scene::Arrival)
        }
    }
    pub fn act(&mut self, k: Key) {
        use Key::*;
        use Scene as S;
        self.cues.push(Cue::Tap);
        self.pulse = Some((k, 0.33));
        match k {
            Tab(i) => {
                self.panel = Panel::Main;
                if i == 0 && self.tab != 0 {
                    self.sel = self.save.equip;
                    self.flip = 0.;
                }
                if i == 3 {
                    if let Some(i) = self.trail {
                        self.location = i;
                    }
                }
                self.tab = i.min(4);
                self.goto(S::Cover);
            }
            Index(i) => {
                self.info = i;
                self.goto(S::Journal)
            }
            Trinkets => {
                let bits = self.save.ticket.as_ref().map_or(0, |t| t.trinkets);
                self.keepsake = if bits == 0 {
                    0
                } else {
                    (bits.trailing_zeros() as usize).min(3)
                };
                self.goto(S::Trinkets)
            }
            Keepsake(i) => {
                self.keepsake = i.min(3);
                self.age = 0.;
            }
            Browse(i) => {
                self.panel = i;
                self.pressed = None;
            }
            Inspect(i) => {
                self.panel = Panel::Fitting;
                self.flip = 0.;
                self.sel = current(i);
                self.slot = 1;
                self.goto(S::Store)
            }
            Location(i) => {
                self.location = i.min(crate::basin::SITES.len() - 1);
            }
            Trail => {
                self.trail = if self.trail == Some(self.location) {
                    None
                } else {
                    Some(self.location)
                };
                self.tab = 2;
                self.panel = Panel::Main;
                self.goto(S::Cover)
            }
            Studio => {
                if !(self.scene == S::Store || (self.scene == S::Cover && self.tab == 0))
                    || self.sheltered
                {
                    return;
                }
                if let Some(old) = self.original.take() {
                    self.save = old;
                } else {
                    self.original = Some(self.save.clone());
                    self.save.ticket = None;
                    self.save.choosing = false;
                    self.save.owned = STOCK | 1;
                    self.save.parts = 255;
                }
                self.sel = self.save.equip;
                self.preview = None;
                self.snap = None;
                self.banner = None;
                self.dirty = true;
            }
            Growth => {
                self.goto(S::Growth);
            }
            Rank(j) if self.scene == S::Growth && j < 3 && self.save.ticket.is_none() => {
                let n = self.save.ranks[j];
                let price = (n as u32 + 1) * 4;
                if n < 5 && self.save.hearts >= price {
                    self.save.hearts -= price;
                    self.save.ranks[j] += 1;
                    self.dirty = true;
                    self.cues.push(Cue::Gift);
                } else {
                    self.cues.push(Cue::Fail);
                }
            }
            Rank(_) => {}
            Seals => {
                if self.scene == S::Cover {
                    self.sel = self.save.equip;
                }
                self.goto(S::Seals)
            }
            Seal(i) => {
                self.save.seals[self.sel] = i % 4;
                self.dirty = true;
                self.cues.push(Cue::Click);
            }
            Mix(i) => {
                self.save.mix = i % 3;
                self.dirty = true;
                self.audition = 1.38;
                self.cues.push(Cue::Shot(self.save.equip));
            }
            Paper(i) => {
                self.save.paper = i % 4;
                self.dirty = true;
            }
            PeopleInk(i) => {
                self.save.people_ink = i % 3;
                self.f.people_ink = self.save.people_ink;
                self.age = 0.16;
                self.dirty = true;
            }
            Spatter(i) => {
                if crate::carmine::red(self.save.marker) {
                    self.save.marker = 0;
                    self.f.marker = 0;
                }
                self.save.spatter = i % 3;
                self.f.spatter = self.save.spatter;
                self.age = 0.16;
                self.dirty = true;
            }
            Visit => self.inspect_site(),
            Spin => self.pull(),
            Options => {
                self.return_to = self.scene;
                self.goto(S::Options);
            }
            Atlas => {
                self.pack_origin = self.scene;
                self.bag_page = 2;
                self.goto(S::Pack);
            }
            Sky(night) => {
                self.night_start = night;
                self.save.horror = false;
                self.dirty = true;
            }
            Dread => {
                self.night_start = false;
                self.save.horror = true;
                self.dirty = true;
            }
            Effects(page) => {
                self.effects = page % 5;
                self.age = 0.22;
            }
            Dye(_) | Tail(_) | Hold(_) | Strength(_) => {
                match k {
                    Dye(v) => {
                        self.save.print.dye = v % 4;
                        if v == 0 && crate::carmine::red(self.save.marker) {
                            self.save.marker = 0;
                            self.f.marker = 0;
                        }
                    }
                    Tail(v) => self.save.print.trail = v % 8,
                    Strength(v) => self.save.print.power = v % 3,
                    Hold(v) => self.save.print.hold = v % 3,
                    _ => unreachable!(),
                }
                self.f.print = self.save.print;
                self.f.spatter = self.save.spatter;
                self.age = if matches!(k, Dye(_)) { 0.45 } else { 0.19 };
                self.dirty = true;
            }
            Marker(v) => {
                self.save.marker = v % crate::pulse::MARKERS.len() as u8;
                self.f.marker = self.save.marker;
                self.age = 0.19;
                self.dirty = true;
            }
            Try(i) => {
                if self.sel == self.save.equip && i / 2 == self.slot && i < 8 {
                    self.preview = Some(i);
                    self.banner = None;
                }
            }
            Deposit => {
                let at = if self.scene == S::Pack {
                    self.pack_origin
                } else {
                    self.scene
                };
                if at == S::Ranch {
                    self.deposit(true)
                } else if at == S::Choice && self.f.bag.coins > 0 {
                    self.deposit(false)
                }
            }
            FindRanch => {
                self.f.bag.pin = None;
                self.f.bag.focus = 4;
                self.bag_page = 2;
            }
            Rest => {
                if self.scene == S::Ranch {
                    self.rest()
                }
            }
            Ride if self.scene == S::Ranch => self.ride_out(),
            Ride => {
                if self.save.ticket.is_some() {
                    self.resume()
                } else {
                    self.start()
                }
            }
            Briefing => {
                if self.save.ticket.is_none() {
                    self.goto(S::Briefing)
                }
            }
            GuidePage(page) => {
                self.info = page.clamp(1, 29);
                self.flip = 1.;
            }
            Ambush | Noon | Midnight | Horde => {
                if self.save.ticket.is_none() {
                    self.launch(
                        k != Horde,
                        matches!(k, Noon | Midnight),
                        k == Midnight,
                        k == Horde,
                    )
                }
            }
            Start => self.start(),
            Shop => {
                self.panel = if self.sheltered {
                    Panel::Rack
                } else {
                    Panel::Main
                };
                self.sel = self.save.equip;
                self.slot = 1;
                self.goto(S::Store)
            }

            Journal => {
                self.info = 1;
                self.goto(S::Journal)
            }
            Help => {
                self.from_help = true;
                self.return_to = self.scene;
                self.goto(S::Guide)
            }
            Back => match self.scene {
                S::Seals if self.tab == 1 && !self.sheltered => self.goto(S::Cover),
                S::Seals => self.goto(S::Store),
                S::Growth if self.tab == 1 => self.goto(S::Cover),
                S::Growth => {
                    self.tab = 1;
                    self.goto(S::Cover)
                }
                S::Discovery => {
                    if self.roll == 0 || self.settled {
                        self.visit = None;
                        self.goto(S::Play)
                    }
                }
                S::Cover if self.panel != Panel::Main => self.panel = Panel::Main,
                S::Cover => {
                    self.tab = 2;
                    self.goto(S::Cover)
                }
                S::Store if self.panel == Panel::Purchase => self.panel = Panel::Fitting,
                S::Store if self.panel == Panel::Fitting && self.sheltered => self.panel = Panel::Rack,
                S::Store if self.panel == Panel::Fitting => {
                    self.panel = Panel::Main;
                    self.goto(S::Cover)
                }
                S::Store if self.sheltered => self.goto(S::Ranch),
                S::Ranch => self.ride_out(),
                S::Options => self.goto(self.return_to),
                S::Guide if self.from_help => self.goto(self.return_to),
                S::Journal => self.goto(S::Cover),

                S::Pack if self.bag_page != 0 => self.bag_page = 0,
                S::Abandon | S::Pack => self.goto(self.pack_origin),
                S::Play => self.blur(),
                S::Pause => self.goto(S::Play),
                S::Choice => {
                    self.pack_origin = S::Choice;
                    self.goto(S::Abandon)
                }
                _ => self.goto(S::Cover),
            },
            GuideNext => {
                if self.from_help {
                    self.goto(self.return_to)
                } else {
                    self.start()
                }
            }
            Roster => {
                if self.save.ticket.is_none() && self.scene == S::Cover {
                    self.tab = 1;
                    self.goto(S::Cover)
                }
            }
            Choose(n) => {
                if n < 6 && (self.scene == S::Cover && self.tab == 1) && self.save.ticket.is_none() {
                    self.save.rider = n;
                    self.dirty = true;
                    self.goto(S::Cover)
                }
            }
            Toggle => {
                self.save.audio = !self.save.audio;
                self.dirty = true
            }
            Flame(i) => {
                self.f.muzzle = i % 12;
                self.save.muzzle = self.f.muzzle;
                self.dirty = true;
                self.age = 0.17;
            }
            Ink(i) => {
                self.age = 0.17;
                self.f.style = i % 3;
                self.save.style = self.f.style;
                self.dirty = true
            }
            Motion => {
                self.save.motion = !self.save.motion;
                self.dirty = true
            }
            Shelf(index) => {
                self.sel = current(index);
                self.panel = Panel::Main;
                self.drag_part = None;
                self.snap = None;
                self.banner = None;
                self.pressed = None;
                self.preview = None;
                self.flip = 1.;
            }
            Left | Right => {
                let inc = if k == Left { -1i32 } else { 1 };
                if self.scene == S::Cover {
                    if self.tab == 1 && self.save.ticket.is_none() {
                        self.save.rider = (self.save.rider as i32 + inc).rem_euclid(6) as u8;
                        self.dirty = true;
                        self.age = 0.;
                        self.flip = inc as f32;
                    }
                    return;
                }
                self.flip = inc as f32;
                if self.scene == S::Pack && self.bag_page == 2 {
                    self.f.bag.pin = None;
                    self.f.bag.focus = (self.f.bag.focus as i32 + inc)
                        .rem_euclid(5 + crate::homestead::TOWNS.len() as i32)
                        as u8;
                } else if self.scene == S::Journal {
                    self.info = if (self.info == 16 && inc > 0) || (self.info == 29 && inc < 0) {
                        28
                    } else if (self.info == 17 && inc < 0) || (self.info == 28 && inc > 0) {
                        29
                    } else if self.info == 29 {
                        17
                    } else if self.info == 28 {
                        16
                    } else if self.info >= 22 {
                        22 + (self.info as i32 - 22 + inc).rem_euclid(6) as usize
                    } else {
                        (self.info as i32 - 1 + inc).rem_euclid(crate::revenant::GUIDE_END as i32)
                            as usize
                            + 1
                    }
                } else {
                    self.preview = None;
                    self.drag_part = None;
                    self.snap = None;
                    self.banner = None;
                    self.pressed = None;
                    let n = RACK.iter().position(|id| *id == self.sel).unwrap_or(0);
                    self.sel = RACK[(n as i32 + inc).rem_euclid(RACK.len() as i32) as usize]
                }
            }
            Buy => {
                if self.save.equip == self.sel {
                    return;
                }
                if self.save.buy(self.sel) {
                    if self.panel == Panel::Purchase {
                        self.panel = Panel::Fitting;
                    }
                    self.preview = None;
                    self.slot = 1;
                    self.dirty = true;
                    self.cues.push(Cue::Buy);
                    self.flip = 0.28;
                    self.banner = None;
                } else {
                    self.cues.push(Cue::Fail);
                    self.message("NEED MORE COINS")
                }
            }
            Slot(i) => {
                self.slot = i.min(3);
                self.preview = None;
                self.snap = None;
                self.banner = None;
            }
            Part(i) if self.sel != self.save.equip || i >= 8 => {}
            Part(i) => match self.save.fit(i) {
                Ok(on) => {
                    self.dirty = true;
                    self.cues.push(Cue::Buy);
                    self.preview = None;
                    self.banner = None;
                    self.snap = if on {
                        Some((i, V(if i % 2 == 0 { 196. } else { 524. }, 1058.), 0.))
                    } else {
                        None
                    };
                    self.pulse = Some((Key::Slot(i / 2), 0.33));
                }
                Err(s) => {
                    self.cues.push(Cue::Fail);
                    self.message(s)
                }
            },
            Pause => self.blur(),
            Pack => {
                self.pack_origin = self.scene;
                self.bag_page = 0;
                self.goto(S::Pack)
            }
            Gear => self.bag_page = if self.bag_page == 1 { 0 } else { 1 },
            Pin(x, y, id) => {
                self.f.bag.pin = Some((V(x as f32, y as f32), id));
                self.f.bag.focus = if id >= 64 {
                    0
                } else if id >= 10 {
                    id - 5
                } else {
                    id.min(4)
                };
            }
            Map => self.bag_page = if self.bag_page == 2 { 0 } else { 2 },
            Reload => self.f.start_reload(),
            Continue => self.goto(S::Play),
            Camp => {
                if self.scene == S::Over {
                    self.goto(S::Cover)
                } else {
                    self.bank()
                }
            }
            Abandon => {
                self.pack_origin = self.scene;
                self.goto(S::Abandon)
            }
            End => {
                self.f.bag = Default::default();
                self.save.ticket = None;
                self.save.choosing = false;
                self.dirty = true;
                self.goto(S::Cover)
            }
            Pick(i) => {
                if self.scene == S::Choice && self.age > 0.33 {
                    self.pick(i)
                }
            }
        }
    }
    pub fn update(&mut self, dt: f32) {
        let dt = dt.clamp(0., 0.12);
        self.t += dt;
        let prev = self.age;
        self.age += dt;
        if self.scene == Scene::Choice && self.f.t.wave % 3 != 0 && self.age >= 3.6 {
            self.pick(0);
            return;
        }
        if self.scene == Scene::Arrival && self.age >= 2.15 {
            self.goto(Scene::Play);
            return;
        }
        if self.scene == Scene::Play && !self.f.t.ambush && !self.f.t.horde {
            let seen = crate::basin::seen(&self.f);
            if seen & !self.save.lore != 0 {
                self.save.lore |= seen;
                self.dirty = true;
            }
        }
        if self.scene == Scene::Discovery && self.roll != 0 && !self.settled {
            self.reels(prev);
        }
        if self.scene == Scene::Options && self.audition > 0. {
            let a = self.audition;
            self.audition -= dt;
            for (at, c) in [
                (1.11, Cue::Human(-31, false)),
                (0.69, Cue::Shot(self.save.equip)),
                (0.43, Cue::Crit(39)),
                (0.21, Cue::Claws(-62, 48, 2)),
            ] {
                if a > at && self.audition <= at {
                    self.cues.push(c)
                }
            }
        } else {
            self.audition = 0.;
        }
        if let Some((i, at, t)) = self.snap {
            self.snap = if t + dt < 0.32 && self.save.motion {
                Some((i, at, t + dt))
            } else {
                None
            };
        }
        if let Some((s, left)) = self.banner {
            self.banner = if left > dt {
                Some((s, left - dt))
            } else {
                None
            }
        }
        if let Some((k, left)) = self.pulse {
            self.pulse = if left > dt {
                Some((k, left - dt))
            } else {
                None
            }
        }
        self.flip = self.flip.signum() * (self.flip.abs() - dt * 4.).max(0.);
        if self.scene == Scene::Play {
            self.carry += dt;
            while self.carry >= STEP {
                let input = if self.keys.len() > 0. {
                    self.walk_to = None;
                    self.keys.unit()
                } else if self.touch.is_some() || self.dir.len() > 0. {
                    self.walk_to = None;
                    self.dir
                } else if let Some(target) = self.walk_to {
                    let delta = target - self.f.hero;
                    if delta.len() <= 18. {
                        self.walk_to = None;
                        ZERO
                    } else {
                        delta.unit() * (delta.len() / 70.).min(1.)
                    }
                } else {
                    ZERO
                };
                self.f.update(input);
                let earned = std::mem::take(&mut self.f.hearts);
                if earned > 0 {
                    self.save.hearts = self.save.hearts.saturating_add(earned);
                    self.dirty = true;
                }
                self.carry -= STEP;
                let f = &self.f;
                if !f.below && f.dead == 0. && f.done == 0. && f.caught.is_none() {
                    let feet = f.hero + crate::plant::BOOTS;
                    if self.ranch_lock {
                        if (feet - crate::prairie::RANCH[self.ranch]).len() > 242. {
                            self.ranch_lock = false;
                        }
                    } else if let Some(j) = crate::prairie::gate(feet) {
                        self.enter_yard(j);
                        break;
                    }
                }
            }
            if self.scene == Scene::Play {
                if !self.f.below {
                    self.provisions();
                }
            }
            self.cues.append(&mut self.f.cues);
            if self.f.done
                > if self.f.boss > 0 {
                    1.95
                } else if self.f.falls.iter().any(|d| d.large() && d.age < 1.04) {
                    1.1
                } else {
                    0.83
                }
            {
                self.settle(true)
            } else if self.f.dead
                > if self.f.meal.is_some_and(|m| m.fatal) {
                    2.66
                } else {
                    1.47
                }
            {
                self.settle(false)
            }
        }
    }
}

// Milestone ownership is idempotent, including on rides from earlier versions.
pub const GRANTS: [usize; 6] = [8, 2, 16, 14, 17, 18];
fn unlocks(s: &mut Save) {
    for &id in GRANTS.iter().take((s.best / 5) as usize) {
        s.owned |= 1u32 << id;
    }
}
