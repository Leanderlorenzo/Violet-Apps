//! Content and persistent ledger. Slot pairs are mutually exclusive. Parts unlock across guns.
pub const DAY: u32 = 88 * 120;
pub const LAND: [&str; 3] = ["DRY CREEK", "BLACKWATER", "IRON RIDGE"];
pub const NAMES: [&str; 25] = [
    "THE KID",
    "SPINDLE",
    "TRAPJAW",
    "NEEDLE",
    "OSSUARY",
    "CROOKBACK",
    "THE BELL",
    "THE HEARSE",
    "THE WIDOW",
    "THE ECLIPSE",
    "GRAVEBLOOM",
    "GLASS TICK",
    "CLEAVER",
    "BROOD MOTHER",
    "SKIPJACK",
    "SILT SHADE",
    "LACE WIDOW",
    "THE JACKAL",
    "SISTER BELL",
    "OLD SMOKE",
    "THE SEXTON",
    "THE BRIDE",
    "THE MINER",
    "THE SWITCHMAN",
    "THE BELL RINGER",
];
#[derive(Clone, Copy, Debug)]
pub struct Gun {
    pub name: &'static str,
    pub class: &'static str,
    pub flavor: &'static str,
    pub price: u32,
    pub dmg: f32,
    pub gap: f32,
    pub reload: f32,
    pub cap: i32,
    pub spread: f32,
    pub pellets: i32,
    pub pierce: i32,
}
// Stable on-disk slot numbers survive the retirement of the first catalogue.
pub const RACK: [usize; 9] = [4, 2, 20, 8, 14, 16, 17, 18, 15];
pub const STOCK: u32 =
    (1 << 4) | (1 << 2) | (1 << 20) | (1 << 8) | (1 << 14) | (1 << 16) | (1 << 17) | (1 << 18) | (1 << 15);
pub fn current(id: usize) -> usize {
    if RACK.contains(&id) {
        id
    } else {
        4
    }
}
pub const GUNS: [Gun; 32] = [
    Gun {
        name: "PEACEMAKER",
        class: "REVOLVER",
        flavor: "EVERY SIXTH SHOT IS A CRITICAL HIT",
        price: 0,
        dmg: 25.,
        gap: 0.345,
        reload: 1.12,
        cap: 6,
        spread: 0.032,
        pellets: 1,
        pierce: 0,
    },
    Gun {
        name: "COACH GUN",
        class: "DOUBLE BARREL",
        flavor: "A FAN OF SIX. SENDS FOES FLYING.",
        price: 60,
        dmg: 14.,
        gap: 0.56,
        reload: 1.14,
        cap: 4,
        spread: 0.168,
        pellets: 6,
        pierce: 0,
    },
    Gun {
        name: "TOMMY GUN",
        class: "RAPID FIRE",
        flavor: "LONG BURSTS. A SWARM OF TINY STINGS.",
        price: 100,
        dmg: 10.,
        gap: 0.103,
        reload: 1.48,
        cap: 20,
        spread: 0.082,
        pellets: 1,
        pierce: 0,
    },
    Gun {
        name: "BUFFALO RIFLE",
        class: "SHARPSHOOTER",
        flavor: "ONE LINE THROUGH FOUR FOES.",
        price: 145,
        dmg: 86.,
        gap: 0.74,
        reload: 1.18,
        cap: 4,
        spread: 0.009,
        pellets: 1,
        pierce: 3,
    },
    Gun {
        name: "MAGNUM",
        class: "HEAVY REVOLVER",
        flavor: "A HEAVY HIT WITH A WIDE BURST.",
        price: 0,
        dmg: 39.,
        gap: 0.49,
        reload: 1.38,
        cap: 7,
        spread: 0.046,
        pellets: 1,
        pierce: 0,
    },
    Gun {
        name: "GATLING",
        class: "MACHINE GUN",
        flavor: "A CONTINUOUS STREAM OF BLACK IRON.",
        price: 0,
        dmg: 7.7,
        gap: 0.067,
        reload: 1.65,
        cap: 40,
        spread: 0.063,
        pellets: 1,
        pierce: 0,
    },
    Gun {
        name: "CARBINE",
        class: "BURST FIRE",
        flavor: "THREE BEATS. THE THIRD PASSES THROUGH.",
        price: 0,
        dmg: 16.,
        gap: 0.445,
        reload: 1.16,
        cap: 18,
        spread: 0.024,
        pellets: 1,
        pierce: 0,
    },
    Gun {
        name: "DERRINGER",
        class: "POCKET PISTOL",
        flavor: "TWO SHOTS WITH EVERY BEAT",
        price: 0,
        dmg: 17.,
        gap: 0.34,
        reload: 1.24,
        cap: 8,
        spread: 0.047,
        pellets: 2,
        pierce: 0,
    },
    Gun {
        name: "BLUNDERBUSS",
        class: "SCATTERGUN",
        flavor: "A RING OF DAMAGE ON CONTACT",
        price: 75,
        dmg: 42.,
        gap: 0.62,
        reload: 1.53,
        cap: 5,
        spread: 0.022,
        pellets: 1,
        pierce: 0,
    },
    Gun {
        name: "REPEATER",
        class: "LEVER ACTION",
        flavor: "GAINS POWER AS IT PASSES THROUGH",
        price: 125,
        dmg: 36.,
        gap: 0.42,
        reload: 1.39,
        cap: 7,
        spread: 0.014,
        pellets: 1,
        pierce: 4,
    },
    Gun {
        name: "AUTOMATIC",
        class: "PISTOL",
        flavor: "JUMPS BETWEEN THREE TARGETS",
        price: 150,
        dmg: 25.,
        gap: 0.32,
        reload: 1.23,
        cap: 9,
        spread: 0.028,
        pellets: 1,
        pierce: 0,
    },
    Gun {
        name: "DRUM GUN",
        class: "RAPID FIRE",
        flavor: "FIRES FASTER WITH EACH EMPTY SLOT",
        price: 190,
        dmg: 11.6,
        gap: 0.137,
        reload: 1.64,
        cap: 26,
        spread: 0.051,
        pellets: 1,
        pierce: 0,
    },
    Gun {
        name: "TRIPLE BARREL",
        class: "SHOTGUN",
        flavor: "THREE SHOTS CURVE TOWARD THE PACK",
        price: 235,
        dmg: 21.,
        gap: 0.49,
        reload: 1.32,
        cap: 6,
        spread: 0.48,
        pellets: 3,
        pierce: 0,
    },
    Gun {
        name: "MP40",
        class: "SUBMACHINE GUN",
        flavor: "THE FIRST PAIR FIRES TOGETHER",
        price: 0,
        dmg: 12.8,
        gap: 0.107,
        reload: 1.26,
        cap: 24,
        spread: 0.024,
        pellets: 1,
        pierce: 0,
    },
    Gun {
        name: "BAR",
        class: "AUTOMATIC RIFLE",
        flavor: "HEAVY SHOTS PUNCH THROUGH A SECOND FOE",
        price: 155,
        dmg: 29.,
        gap: 0.225,
        reload: 1.52,
        cap: 14,
        spread: 0.013,
        pellets: 1,
        pierce: 1,
    },
    Gun {
        name: "LEWIS",
        class: "MACHINE GUN",
        flavor: "EVERY EIGHTH SHOT HITS CRITICAL",
        price: 175,
        dmg: 11.4,
        gap: 0.093,
        reload: 1.84,
        cap: 32,
        spread: 0.045,
        pellets: 1,
        pierce: 0,
    },
    Gun {
        name: "TWIN REVOLVERS",
        class: "AKIMBO",
        flavor: "LEFT. RIGHT. REPEAT.",
        price: 180,
        dmg: 20.,
        gap: 0.159,
        reload: 1.3,
        cap: 12,
        spread: 0.06,
        pellets: 1,
        pierce: 0,
    },
    Gun {
        name: "MINIGUN",
        class: "HEAVY",
        flavor: "SPINS UP. WALK 20% SLOWER.",
        price: 240,
        dmg: 7.6,
        gap: 0.063,
        reload: 1.96,
        cap: 60,
        spread: 0.083,
        pellets: 1,
        pierce: 0,
    },
    Gun {
        name: "FLAMETHROWER",
        class: "FIRE",
        flavor: "SHORT REACH. SCORCH A CROWD.",
        price: 250,
        dmg: 6.8,
        gap: 0.094,
        reload: 1.65,
        cap: 33,
        spread: 0.21,
        pellets: 3,
        pierce: 2,
    },
    Gun {
        name: "DESERT EAGLE",
        class: "HEAVY PISTOL",
        flavor: "A HARD KICK IN BOTH DIRECTIONS",
        price: 0,
        dmg: 58.,
        gap: 0.54,
        reload: 1.34,
        cap: 7,
        spread: 0.018,
        pellets: 1,
        pierce: 1,
    },
    Gun {
        name: "R5",
        class: "AUTOMATIC",
        flavor: "LIGHT ON YOUR FEET",
        price: 0,
        dmg: 14.,
        gap: 0.116,
        reload: 1.41,
        cap: 24,
        spread: 0.059,
        pellets: 1,
        pierce: 0,
    },
    Gun {
        name: "SCAR",
        class: "BATTLE RIFLE",
        flavor: "SHORT AND HEAVY THREE SHOT BURSTS",
        price: 80,
        dmg: 24.,
        gap: 0.51,
        reload: 1.49,
        cap: 21,
        spread: 0.046,
        pellets: 1,
        pierce: 0,
    },
    Gun {
        name: "BOLT RIFLE",
        class: "WESTERN RIFLE",
        flavor: "ONE STROKE THROUGH THE WHOLE LINE",
        price: 65,
        dmg: 105.,
        gap: 0.84,
        reload: 1.3,
        cap: 5,
        spread: 0.007,
        pellets: 1,
        pierce: 4,
    },
    Gun {
        name: "THROWING KNIVES",
        class: "BLADES",
        flavor: "SPIN THROUGH A SECOND TARGET",
        price: 0,
        dmg: 34.,
        gap: 0.292,
        reload: 1.02,
        cap: 8,
        spread: 0.026,
        pellets: 1,
        pierce: 1,
    },
    Gun {
        name: "PALE RIDER",
        class: "SIXGUN",
        flavor: "THE LAST ROUND ALWAYS CRITS",
        price: 0,
        dmg: 33.,
        gap: 0.37,
        reload: 1.1,
        cap: 6,
        spread: 0.022,
        pellets: 1,
        pierce: 0,
    },
    Gun {
        name: "CHURCH BELL",
        class: "SCATTERGUN",
        flavor: "A PEAL THAT DRIVES THE PACK BACK",
        price: 75,
        dmg: 15.,
        gap: 0.61,
        reload: 1.36,
        cap: 3,
        spread: 0.19,
        pellets: 7,
        pierce: 0,
    },
    Gun {
        name: "HAILSTORM",
        class: "CHAIN GUN",
        flavor: "MORE HASTE AS THE BELT RUNS LOW",
        price: 120,
        dmg: 10.,
        gap: 0.097,
        reload: 2.02,
        cap: 44,
        spread: 0.114,
        pellets: 1,
        pierce: 0,
    },
    Gun {
        name: "MILLSTONE",
        class: "SAW",
        flavor: "TEARS THROUGH CROWDS AND RICOCHETS",
        price: 135,
        dmg: 52.,
        gap: 0.63,
        reload: 1.67,
        cap: 5,
        spread: 0.04,
        pellets: 1,
        pierce: 3,
    },
    Gun {
        name: "LAST RITES",
        class: "COFFIN GUN",
        flavor: "FIRST SHOT ALWAYS CRITS",
        price: 90,
        dmg: 47.,
        gap: 0.506,
        reload: 1.28,
        cap: 4,
        spread: 0.029,
        pellets: 1,
        pierce: 1,
    },
    Gun {
        name: "LAMPLIGHTER",
        class: "LANTERN",
        flavor: "FIRE LIGHTS UP NEARBY SHADOWS",
        price: 120,
        dmg: 20.,
        gap: 0.143,
        reload: 1.7,
        cap: 15,
        spread: 0.089,
        pellets: 1,
        pierce: 1,
    },
    Gun {
        name: "JACKAL",
        class: "FANG",
        flavor: "TWO BITES WITH EVERY SHOT",
        price: 105,
        dmg: 27.,
        gap: 0.46,
        reload: 1.09,
        cap: 6,
        spread: 0.056,
        pellets: 2,
        pierce: 0,
    },
    Gun {
        name: "WITNESS",
        class: "THE EYE",
        flavor: "EVERY THIRD SHOT IS CRITICAL",
        price: 155,
        dmg: 37.,
        gap: 0.416,
        reload: 1.3,
        cap: 9,
        spread: 0.026,
        pellets: 1,
        pierce: 2,
    },
];
pub const SLOTS: [&str; 4] = ["EYE", "CHARM", "POUCH", "RUNE"];
pub struct Part(pub &'static str, pub &'static str, pub u32, pub i32);
pub const PARTS: [Part; 8] = [
    Part("OWL EYE", "60% TIGHTER AIM", 15, 15),
    Part("EVIL EYE", "+18% CRIT CHANCE", 55, 35),
    Part("LUCKY TOOTH", "+22% DAMAGE", 50, 35),
    Part("SPUR", "20% FASTER FIRE", 40, 30),
    Part("DEEP POCKET", "+50% CAPACITY", 45, 30),
    Part("QUICK DRAW", "35% LESS RELOAD TIME", 35, 25),
    Part("GHOST INK", "PIERCE ONE MORE FOE", 65, 40),
    Part("FROSTBITE", "SLOW FOES ON HIT", 40, 25),
];
pub fn points(mask: u16) -> i32 {
    PARTS
        .iter()
        .enumerate()
        .filter(|(i, _)| mask & (1 << i) != 0)
        .map(|(_, p)| p.3)
        .sum()
}
pub fn switch(mask: u16, i: usize) -> u16 {
    if mask & (1 << i) != 0 {
        mask & !(1 << i)
    } else {
        (mask & !(1 << (i ^ 1))) | (1 << i)
    }
}
pub const CARDS: [(&str, &str, u8); 20] = [
    ("HARDTACK", "+1 MAX HEART AND HEAL TWO", 8),
    ("HOT HEELS", "RUN 14% FASTER", 5),
    ("BLACK POWDER", "+22% DAMAGE", 99),
    ("LITTLE LIGHTNING", "FIRE 18% FASTER", 12),
    ("QUICK RELOAD", "RELOAD 25% FASTER", 6),
    ("BAD PENNY", "+9% CRITICAL CHANCE", 7),
    ("WIDE BRIM", "+1 BLOCK EACH WAVE", 3),
    ("PIERCING", "PASS THROUGH ONE MORE FOE", 3),
    ("COLD FRONT", "HITS CHILL FOES FOR LONGER", 3),
    ("DOUBLE SHOT", "ADD A FULL POWER SHOT", 3),
    ("PAYDAY", "EARN 35% MORE COINS", 4),
    ("MEDICINE SHOW", "HEAL TO FULL NOW", 99),
    ("LAST LAUGH", "LAST ROUND DOES +100% DAMAGE", 5),
    ("HOT COFFEE", "HEAL ONE EVERY THIRD WAVE", 1),
    ("INK BLOT", "KILLS SPLASH DAMAGE NEARBY", 4),
    ("CHAIN SHOT", "JUMP TO THE NEXT FOE", 3),
    ("BIG POCKETS", "+30% CAPACITY", 6),
    ("SPITE", "HURT ALL FOES WHEN HIT", 5),
    ("SILVER LINING", "STAY INVULNERABLE LONGER", 4),
    ("STOLEN TIME", "FOES TAKE 14% LONGER TO STRIKE", 4),
];
#[derive(Clone, Debug, PartialEq)]
pub struct Ticket {
    pub ranks: [u8; 3],
    pub seal: u8,
    pub noon: bool,
    pub midnight: bool,
    pub horde: bool,
    pub blackout: bool,
    pub paths: u8,
    pub curse: bool,
    pub relic: bool,
    pub ambush: bool,
    pub wave: u32,
    pub hp: i32,
    pub gun: usize,
    pub mods: u16,
    pub buffs: [u8; 20],
    pub kills: u32,
    pub cash: u32,
    pub seed: u32,
    pub clock: u32,
    pub score: u32,
    pub xp: u32,
    pub trinkets: u8,
    pub stop: Stop,
}
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Stop {
    pub ranch: u8,
    pub left: u32,
    // A ranch may interrupt the two boss calls. The living pack regroups
    // offstage on restore, but keeps its wounds, lineage and attack phase.
    pub pack: Vec<[u32; 8]>,
    pub count: u32,
    pub shield: u8,
    pub opened: Vec<(i32, i32, u8)>,
}
// Each pair shares one prerequisite. Picking a branch closes its sibling.
pub const FORKS: [usize; 4] = [4, 8, 5, 7];
pub const PATHS: [(&str, &str); 8] = [
    ("DOUBLE DAWN", "FIRST ROUND FIRES TWICE"),
    ("BACK IN THE SADDLE", "RELOAD GIVES A SHORT SHIELD"),
    ("WHITEOUT", "CHILL ALSO SLOWS NEARBY FOES"),
    ("BRITTLE", "CHILLED FOES TAKE +55%"),
    ("BLOOD DEBT", "CRITS RESTORE TWO ROUNDS"),
    ("HANGMAN", "TRIPLE DAMAGE ON CRITS"),
    ("RAIL SPIKE", "SHOTS PIERCE THREE MORE"),
    ("FORKED RIVER", "SHOTS JUMP TO A SECOND FOE"),
];
impl Ticket {
    pub fn path(&self, n: usize) -> bool {
        self.paths & (1 << n) != 0
    }
    pub fn open_pair(&self, i: usize) -> bool {
        self.buffs[FORKS[i]] >= 2 && self.paths & (3 << (2 * i)) == 0
    }

    pub fn max(&self) -> i32 {
        5 + self.buffs[0] as i32 + self.ranks[0] as i32
    }
    pub fn stat(&self) -> Gun {
        let mut g = GUNS[self.gun];
        g.dmg *= 1. + self.ranks[1] as f32 * 0.09 + if self.relic { 0.25 } else { 0. };
        g.reload *= 0.92f32.powi(self.ranks[2] as i32);
        g.dmg *= 1. + (self.xp / 50).min(20) as f32 * 0.035;
        if self.trinkets & 2 != 0 {
            g.dmg *= 1.12;
        }
        if self.trinkets & 4 != 0 {
            g.reload *= 0.84;
        }
        let b = self.buffs;
        let m = self.mods;
        g.dmg *= (1. + b[2] as f32 * 0.22) * if m & 4 != 0 { 1.22 } else { 1. };
        g.reload *= 0.80f32.powi(b[4] as i32) * if m & 32 != 0 { 0.65 } else { 1. };
        g.cap = (g.cap as f32 * (1. + 0.3 * b[16] as f32 + if m & 16 != 0 { 0.50 } else { 0. })).round()
            as i32;
        g.gap /= (1. + b[3] as f32 * 0.18) * if m & 8 != 0 { 1.2 } else { 1. };
        if m & 1 != 0 {
            g.spread *= 0.4
        }
        g.pierce += 3 * i32::from(self.path(6)) + b[7] as i32 + if m & 64 != 0 { 1 } else { 0 };
        g
    }
    pub fn pick(&mut self, i: usize) {
        if i >= 20 {
            if (23..31).contains(&i) && self.open_pair((i - 23) / 2) {
                self.paths |= 1 << (i - 23);
            }
            return;
        }
        if i != 11 {
            self.buffs[i] = (self.buffs[i] + 1).min(CARDS[i].2)
        }
        if i == 0 {
            self.hp = (self.hp + 2).min(self.max())
        }
        if i == 11 {
            self.hp = self.max()
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Print {
    pub dye: u8,
    pub trail: u8,
    pub power: u8,
    pub hold: u8,
}
impl Default for Print {
    fn default() -> Self {
        Self {
            dye: 0,
            trail: 0,
            power: 1,
            hold: 1,
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Save {
    pub hearts: u32,
    pub ranks: [u8; 3],
    pub mix: u8,
    pub paper: u8,
    pub spatter: u8,
    pub people_ink: u8,
    pub seals: [u8; GUNS.len()],
    pub lore: u32,
    pub coins: u32,
    pub owned: u32,
    pub parts: u16,
    pub load: [u16; GUNS.len()],
    pub equip: usize,
    pub best: u32,
    pub total: u32,
    pub bosses: u32,
    pub runs: u32,
    pub audio: bool,
    pub motion: bool,
    pub style: u8,
    pub muzzle: u8,
    pub marker: u8,
    pub print: Print,
    pub horror: bool,
    pub rider: u8,
    pub high: u32,
    pub reward: u32,
    pub choosing: bool,
    pub ticket: Option<Ticket>,
}
impl Default for Save {
    fn default() -> Self {
        Self {
            coins: 20,
            hearts: 0,
            ranks: [0; 3],
            mix: 0,
            paper: 0,
            spatter: 0,
            people_ink: 1,
            seals: [0; GUNS.len()],
            lore: 0,
            owned: 1 | (1 << 4) | (1 << 20),
            parts: 1 << 2,
            load: [0; GUNS.len()],
            equip: 4,
            best: 0,
            total: 0,
            bosses: 0,
            runs: 0,
            audio: true,
            motion: true,
            style: 2,
            muzzle: 9,
            marker: 0,
            print: Print {
                dye: 2,
                ..Print::default()
            },
            horror: false,
            rider: 0,
            high: 0,
            reward: 0,
            choosing: false,
            ticket: None,
        }
    }
}
impl Save {
    pub fn fresh(&self, seed: u32) -> Ticket {
        Ticket {
            ambush: false,
            ranks: self.ranks,
            seal: self.seals[self.equip],
            noon: false,
            midnight: false,
            horde: false,
            blackout: false,
            paths: 0,
            curse: false,
            relic: false,
            wave: 1,
            hp: 5 + self.ranks[0] as i32,
            gun: self.equip,
            mods: self.load[self.equip],
            buffs: [0; 20],
            kills: 0,
            cash: 0,
            seed,
            clock: 0,
            score: 0,
            xp: 0,
            trinkets: 0,
            stop: Stop::default(),
        }
    }
    pub fn buy(&mut self, i: usize) -> bool {
        if !RACK.contains(&i) {
            return false;
        }
        if self.owned & (1 << i) == 0 {
            if self.coins < GUNS[i].price {
                return false;
            }
            self.coins -= GUNS[i].price;
            self.owned |= 1 << i
        }
        self.equip = i;
        true
    }
    pub fn fit(&mut self, i: usize) -> Result<bool, &'static str> {
        let load = &mut self.load[self.equip];
        let next = switch(*load, i);
        if points(next) > 100 {
            return Err("OVER 100 POINTS");
        }
        if self.parts & (1 << i) == 0 {
            if self.coins < PARTS[i].2 {
                return Err("NEED MORE COINS");
            }
            self.coins -= PARTS[i].2;
            self.parts |= 1 << i
        }
        *load = next;
        Ok(next & (1 << i) != 0)
    }
    pub fn encode(&self) -> String {
        let mut a = vec![
            if self.choosing { 7 } else { 6 },
            self.coins,
            self.owned as u32,
            self.parts as u32,
            self.equip as u32,
            self.best,
            self.total,
            self.bosses,
            self.runs,
            self.audio as u32,
            self.motion as u32,
        ];
        a.extend(self.load[..5].iter().map(|x| *x as u32));
        if let Some(t) = &self.ticket {
            a.extend([
                t.wave,
                t.hp as u32,
                t.gun as u32,
                t.mods as u32,
                t.kills,
                t.cash,
                t.seed,
            ]);
            a.extend(t.buffs.iter().map(|x| *x as u32));
            a.push(self.reward);
            a.push(t.clock)
        }
        a.extend([
            self.style as u32,
            self.high,
            self.ticket.as_ref().map_or(0, |t| t.score),
        ]);
        // Keep the 1.8 body readable and append a versioned ride record.
        a[0] += 2;
        a.extend([self.load[5] as u32, self.load[6] as u32]);
        if let Some(t) = &self.ticket {
            let p = &t.stop;
            a.extend([
                t.xp,
                t.trinkets as u32,
                p.ranch as u32,
                p.left,
                p.count,
                p.shield as u32,
                p.opened.len() as u32,
            ]);
            for &(x, y, k) in &p.opened {
                a.extend([x as u32, y as u32, k as u32])
            }
            a.push(p.pack.len() as u32);
            for row in &p.pack {
                a.extend(row)
            }
        }
        a[0] += 2;
        a.push(self.muzzle as u32);
        // Append-only so all earlier checkpoint layouts still open.
        a[0] += 2;
        a.extend(self.load[7..13].iter().map(|&x| x as u32));
        a.push(self.rider as u32);
        a[0] += 2;
        // Legacy bit two is Nightmare. Extend the marker index around it.
        let marker = self.marker as u32;
        a.push((marker & 3) | (4 * u32::from(self.horror)) | ((marker & 12) << 1));
        a[0] += 2;
        a.push((self.print.dye + 4 * (self.print.trail % 5) + 20 * self.print.hold) as u32);
        a[0] += 2;
        a.extend(self.load[13..16].iter().map(|&n| n as u32));
        a.push(
            (self.print.trail + 8 * self.print.power) as u32
                + 24 * u32::from(self.ticket.as_ref().is_some_and(|t| t.ambush)),
        );
        a[0] += 2;
        a.extend(self.load[16..19].iter().map(|&v| v as u32));
        a.extend([
            self.hearts,
            self.mix as u32,
            self.paper as u32,
            // Older saves have just the shape (0..2). The zero bank means Medium.
            self.spatter as u32 + 3 * [1, 0, 2][self.people_ink as usize],
            self.lore,
            self.ticket.as_ref().map_or(0, |t| {
                t.noon as u32
                    + 2 * t.curse as u32
                    + 4 * t.relic as u32
                    + 8 * t.seal as u32
                    + 32 * t.midnight as u32
                    + 64 * t.horde as u32
                    + 128 * t.blackout as u32
                    + 256 * u32::from(t.paths)
            }),
        ]);
        a.extend(self.ranks.map(u32::from));
        a.extend(self.seals[..19].iter().map(|&n| u32::from(n)));
        // Keep the original 31-field tail intact. New IDs and their seals
        // share one append-only extension. Old saves default to empty slots.
        a[0] += 2;
        for i in 19..GUNS.len() {
            a.push(self.load[i] as u32 | ((self.seals[i] as u32) << 8));
        }
        a.iter().map(u32::to_string).collect::<Vec<_>>().join(" ")
    }
    pub fn decode(raw: &str) -> Option<Self> {
        let mut a = raw
            .split_ascii_whitespace()
            .map(str::parse::<u32>)
            .collect::<Result<Vec<_>, _>>()
            .ok()?;
        let mut print = Print::default();
        let mut ambush = false;
        let mut more = vec![];
        let expanded = matches!(a.first(), Some(22 | 23));
        let mut added = vec![];
        if expanded {
            let count = GUNS.len() - 19;
            if a.len() <= count {
                return None;
            }
            added = a.split_off(a.len() - count);
            if added.iter().any(|&x| x >= 1024) {
                return None;
            }
            a[0] -= 2;
        }
        let perch = matches!(a.first(), Some(20 | 21));
        let mut rec = vec![0; 31];
        if perch {
            if a.len() < 32 {
                return None;
            }
            rec = a.split_off(a.len() - 31);
            if rec[4] > 2
                || rec[5] > 3
                || rec[6] > 8
                || rec[8] > 65535
                || (rec[8] >> 8) & (rec[8] >> 9) & 0x55 != 0
                || rec[9..12].iter().any(|&v| v > 5)
                || rec[12..].iter().any(|&v| v > 3)
            {
                return None;
            }
            a[0] -= 2;
        }
        let extended = matches!(a.first(), Some(18 | 19));
        if extended {
            if a.len() < 5 {
                return None;
            }
            let options = a.pop()?;
            if options >= 48 {
                return None;
            }
            ambush = options >= 24;
            print.trail = (options % 8) as u8;
            print.power = (options / 8 % 3) as u8;
            more = a.split_off(a.len() - 3);
            a[0] -= 2;
        }
        if matches!(a.first(), Some(16 | 17)) {
            let v = a.pop()?;
            if v >= 60 || a.is_empty() {
                return None;
            }
            print.dye = (v % 4) as u8;
            print.hold = (v / 20) as u8;
            if !extended {
                print.trail = (v / 4 % 5) as u8;
            }
            a[0] -= 2;
        }
        let (marker, horror) = if matches!(a.first(), Some(14 | 15)) {
            let options = a.pop()?;
            let marker = (options & 3) | ((options & 24) >> 1);
            if options > if perch { 31 } else { 7 }
                || marker as usize >= crate::pulse::MARKERS.len()
                || a.is_empty()
            {
                return None;
            }
            a[0] -= 2;
            (marker as u8, options & 4 != 0)
        } else {
            (0, false)
        };
        let mut rider = 0;
        let mut extra = vec![];
        if matches!(a.first(), Some(12 | 13)) {
            if a.len() < 29 {
                return None;
            }
            let v = a.pop()?;
            if v > if perch { 5 } else { 3 } {
                return None;
            }
            rider = v as u8;
            extra = a.split_off(a.len() - 6);
            a[0] -= 2;
        }
        let muzzle = if matches!(a.first(), Some(10 | 11)) {
            let n = a.pop()?;
            if n > 11 {
                return None;
            }
            a[0] -= 2;
            n as u8
        } else {
            0
        };
        let modern = matches!(a.first(), Some(8 | 9));
        let mut ext = vec![0; 9];
        let mut pack = vec![];
        if modern {
            let at = match a.len() {
                21 => 19,
                57.. => 48,
                _ => return None,
            };
            ext = a.split_off(at);
            a[0] -= 2;
            if at == 48 {
                if ext[3] > 15
                    || ext[4] as usize > crate::prairie::RANCH.len()
                    || ext[5] > 64
                    || ext[6] > 512
                    || ext[7] > 255
                    || ext[8] > 8192
                {
                    return None;
                }
                let end = 9 + ext[8] as usize * 3;
                let size = *ext.get(end)? as usize;
                if size > 64 || ext.len() != end + 1 + size * 8 {
                    return None;
                }
                for r in ext[end + 1..].chunks_exact(8) {
                    let hp = f32::from_bits(r[3]);
                    let max = f32::from_bits(r[4]);
                    if !(1..=9).contains(&r[0])
                        || r[1]
                            > if perch {
                                4 + crate::revenant::LAST as u32
                            } else {
                                10
                            }
                        || r[2] > 1024
                        || !(0. < hp && hp <= max && max.is_finite())
                        || r[5] > 2
                        || r[6] > 2
                        // The high bit carries the mounted posse leader, only on human roles.
                        || (r[7]&0x7fff_ffff)>1_000_000
                        || (r[7]>>31 != 0 && !(5..=7).contains(&r[1]))
                    {
                        return None;
                    }
                    pack.push(r.try_into().ok()?);
                }
                ext.truncate(end);
            }
        }
        let (style, high, score) = if matches!(a.first(), Some(6 | 7)) {
            if !matches!(a.len(), 19 | 48) {
                return None;
            }
            let score = a.pop()?;
            let high = a.pop()?;
            let style = a.pop()?;
            if style > 2 {
                return None;
            }
            a[0] -= 2;
            (style as u8, high, score)
        } else {
            (0, 0, 0)
        };
        if !matches!(a.len(), 16 | 43 | 44 | 45)
            || !(4..=5).contains(&a[0])
            || (a[0] == 5 && a.len() < 43)
            || a[4] as usize >= GUNS.len()
            || (!expanded && (a[4] >= 19 || a[2] >= 1 << 19))
            || a[3] > 255
            || a[2] & 1 == 0
            || a[2] & (1 << a[4]) == 0
        {
            return None;
        }
        let mut s = Self {
            choosing: a[0] == 5,
            style,
            muzzle,
            marker,
            print,
            horror,
            rider,
            high,
            coins: a[1],
            owned: a[2],
            parts: a[3] as u16,
            equip: a[4] as usize,
            best: a[5],
            total: a[6],
            bosses: a[7],
            runs: a[8],
            audio: a[9] != 0,
            motion: a[10] != 0,
            ..Self::default()
        };
        s.hearts = rec[3];
        s.mix = rec[4] as u8;
        s.paper = rec[5] as u8;
        s.spatter = (rec[6] % 3) as u8;
        s.people_ink = [1, 0, 2][(rec[6] / 3) as usize];
        s.lore = rec[7];
        for (x, y) in s.ranks.iter_mut().chain(&mut s.seals).zip(&rec[9..]) {
            *x = *y as u8;
        }
        if perch {
            more.extend_from_slice(&rec[0..3]);
        }
        let valid = |x: u32| x & !a[3] == 0 && (x & (x >> 1) & 85) == 0 && points(x as u16) <= 100;
        for (i, word) in added.into_iter().enumerate() {
            if !valid(word & 255) {
                return None;
            }
            s.load[19 + i] = (word & 255) as u16;
            s.seals[19 + i] = (word >> 8) as u8;
        }
        for i in 0..5 {
            if !valid(a[11 + i]) {
                return None;
            }
            s.load[i] = a[11 + i] as u16
        }
        for (i, x) in extra.into_iter().chain(more).enumerate() {
            if !valid(x) {
                return None;
            }
            s.load[i + 7] = x as u16;
        }
        if !modern {
            s.owned |= 96;
        }
        for i in 0..2 {
            if !valid(ext[i]) {
                return None;
            }
            s.load[5 + i] = ext[i] as u16;
        }
        if a.len() >= 43 {
            s.reward = a.get(43).copied().unwrap_or(0);
            if a[16] == 0
                || (ambush && a[16] > 5)
                || (ambush && rec[8] & 64 != 0)
                || (rec[8] & 32 != 0 && (!ambush || rec[8] & 1 == 0))
                || a[16] > 10000000
                || a[18] as usize >= GUNS.len()
                || (!expanded && a[18] >= 19)
                || !valid(a[19])
                || a[2] & (1 << a[18]) == 0
            {
                return None;
            }
            let mut t = Ticket {
                ambush,
                midnight: rec[8] & 32 != 0,
                horde: rec[8] & 64 != 0,
                blackout: rec[8] & 128 != 0,
                paths: (rec[8] >> 8) as u8,
                noon: ambush && rec[8] & 1 != 0,
                curse: rec[8] & 2 != 0,
                relic: rec[8] & 4 != 0,
                seal: ((rec[8] / 8) % 4) as u8,
                ranks: s.ranks,
                wave: a[16],
                hp: a[17] as i32,
                gun: a[18] as usize,
                mods: a[19] as u16,
                kills: a[20],
                cash: a[21],
                seed: a[22],
                score,
                xp: ext[2],
                trinkets: ext[3] as u8,
                stop: Stop {
                    pack,
                    ranch: ext[4] as u8,
                    left: ext[5],
                    count: ext[6],
                    shield: ext[7] as u8,
                    opened: ext[9..]
                        .chunks_exact(3)
                        .map(|v| (v[0] as i32, v[1] as i32, v[2] as u8))
                        .collect(),
                },
                clock: a.get(44).copied().unwrap_or(0) % DAY,
                buffs: [0; 20],
            };
            for i in 0..20 {
                // Rook allowed three ranks of Hot Coffee. Fold those into one recovery pulse.
                if i == 13 && a[23 + i] <= 3 {
                    a[23 + i] = a[23 + i].min(1);
                }
                if a[23 + i] > CARDS[i].2 as u32 {
                    return None;
                }
                t.buffs[i] = a[23 + i] as u8
            }
            if t.hp <= 0 || t.hp > t.max() {
                return None;
            }
            s.ticket = Some(t);
        }
        Some(s)
    }
}
