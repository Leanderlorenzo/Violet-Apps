//! The expression belongs to a sequence of actions. The shoulder follows
//! each shot, while the jaw and eyes hold their intention until a lull.
use crate::ink::*;

#[derive(Clone, Copy, Default)]
pub struct Acting {
    pub look: u8,
    pub focus: f32,
    pub rear: bool,
    pub offhand: bool,
    pub kick: f32,
    pub brace: f32,
    rate: f32,
    hold: f32,
    takes: u32,
    pub weapon: usize,
    pub held: f32,
    pub dread:f32,
    pub sprint:f32,
}

impl Acting {
    pub fn fire(&mut self, rider: u8, gap: f32) {
        if self.focus == 0. && self.hold <= 0. {
            self.look = ([0, 1, 2, 1, 0, 2][(self.takes % 6) as usize] + rider) % 3;
            self.takes = self.takes.wrapping_add(1);
            self.held = 0.;
        }
        // Hold even a slow single-shot pose until its follow-up is due.
        self.hold = 0.68_f32.max(gap + 0.14);
        self.rate = (self.rate.max(0.) + 73. * (1. - self.kick.max(0.) * 0.72)).min(80.);
    }
    pub fn advance(&mut self, dt: f32, vertical: f32) {
        if vertical < -0.56 {
            self.rear = true;
        }
        if vertical > -0.36 {
            self.rear = false;
        }
        self.focus = (self.focus + dt * if self.hold > 0. { 8. } else { -3.5 }).clamp(0., 1.);
        if self.hold > 0. {
            self.held = (self.held + dt).min(10.);
        }
        self.hold = (self.hold - dt).max(0.);
        // A damped impulse, integrated at the fixed simulation step. No reset
        // of the shoulder position on successive shots. The chest trails it.
        self.rate -= dt * (1420. * self.kick + 39. * self.rate);
        self.kick = (self.kick + dt * self.rate).clamp(-0.16, 1.18);
        self.brace += (self.kick - self.brace) * (dt * 25.).min(1.);
    }
}

// Switch complete drawings on the exposure sheet. The moving shoulder
// can still settle each frame without interpolating a pupil into a brow.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cel {
    Quiet,
    Blink,
    Check,
    Squint,
    Grit,
    Shout,
    Grin,
    Glare,
    Sight,
    Whistle,
    Clench,
    Startled,
    Resolve,
    SideEye,
}
pub fn cel(pose: Acting, lid: f32, load: f32) -> Cel {
    use Cel::*;
    if load > 0.46 {
        return Check;
    }
    if pose.focus < 0.31 {
        if lid>0.5 {return Blink;}
        if pose.dread>0.47{return Startled;}
        if pose.sprint>0.52{return Resolve;}
        return Quiet;
    }
    let first = match pose.weapon {
        1 | 8 | 12 | 25 => Shout,
        2 | 11 | 13 | 26 => Grin,
        3 | 9 | 14 | 22 | 23 => Sight,
        5 | 15 | 17 => Grit,
        16 | 30 => Whistle,
        4 | 19 | 24 | 28 => Clench,
        18 | 27 | 29 | 31 => Glare,
        6 | 10 | 20 | 21 => Squint,
        _ => [Squint, Glare, Grin][pose.look as usize % 3],
    };
    let attack=match pose.look {
        1=>match first {Grin|Glare=>Sight, Clench|Grit=>Glare, _=>Clench},
        2=>match first {Sight|Squint=>Glare, Shout=>Grit, _=>SideEye},
        _=>first,
    };
    // Hold an ink drawing for a complete beat, irrespective of fire rate.
    if pose.held<0.67 {return attack;}
    if pose.dread>0.55 && pose.held>1.3 {return Startled;}
    match attack {
        Grit|Clench=>Shout,
        Shout|Glare=>Sight,
        Grin|Whistle=>Resolve,
        Sight|Squint=>Clench,
        _=>Glare
    }
}
pub fn features(p: &mut Pen, costume: u8, pose: Acting, lid: f32, load: f32) {
    use Cel::*;
    let look = cel(pose, lid, load);
    let dot = |p: &mut Pen, x, y| p.dot(x, y, 1.75, K);
    match look {
        Startled => {
            p.ink("-8 -4 -5 -7 -1 -7 M 5 -6 9 -6 11 -3 M -3 8 1 6 7 7",1.8);
            for x in [-3.,6.8]{
                p.oval(x,0.,3.26,3.74,W,1.38,K);p.dot(x+0.98,-0.46,1.47,K);
            }
        }
        SideEye => {
            p.ink("-8 -4 -3 -2 1 -3 M 5 -3 10 -5 M -6 0 -2 1 0 0 M 0 7 8 6",2.24);
            p.dot(8.,0.,2.39,K);
        }
        Resolve => {
            p.ink("-7 -4 1 -1 M 5 -1 11 -5 M -3 8 0 6 8 7",2.4);
            dot(p,-2.,1.2);dot(p,8.,1.3)
        }
        Quiet | Blink => {
            if look == Blink {
                p.ink("-4 1 0 1 M 6 1 10 1", 1.93)
            } else {
                dot(p, -1.8, 0.);
                dot(p, 7., -0.2);
            }
            if costume == 8 {
                p.ink("-6 -5 0 -3 M 6 -3 10 -5", 1.75)
            }
            p.ink(
                match costume {
                    4 => "-3 6 Q 3 10 9 5",
                    5 => "0 8 Q 4 4 8 7",
                    6 | 7 => "-3 6 Q 4 10 8 6",
                    _ => "-2 7 Q 3 6 8 7",
                },
                1.84,
            );
        }
        Check => {
            p.ink("-6 -2 Q -4 1 0 0 M 4 0 Q 8 1 10 -2 M -5 8 Q -2 6 3 8", 1.82);
            dot(p, -4., 2.);
            dot(p, 5., 2.)
        }
        Squint => {
            p.ink("-6 -4 1 -1 -5 2 M 5 -2 10 -4 M -1 8 Q 4 5 9 7", 2.08);
            dot(p, 8., 0.7)
        }
        Glare => {
            p.ink("-6 -5 1 -2 M 5 -2 11 -5 M -3 7 8 6 9 8", 2.08);
            dot(p, -1., 1.);
            dot(p, 7.8, 0.6)
        }
        Sight => {
            p.ink("-6 -1 Q -3 2 1 0 M 5 -3 11 -3 M 1 7 8 8", 2.05);
            p.oval(7.7, 0.9, 2.6, 2.68, W, 1.3, K);
            p.dot(8.7, 0.85, 1.43, K)
        }
        Grin => {
            p.ink("-6 -3 0 -1 M 6 -2 10 -4", 1.82);
            dot(p, -1., 1.);
            dot(p, 8., 0.8);
            p.ink("-3 7 Q 2 8 8 6", 1.92)
        }
        Whistle => {
            p.ink("-6 -3 Q -3 -6 0 -4 M 6 -4 10 -3", 1.67);
            dot(p, -1., 0.3);
            dot(p, 8., 0.);
            p.ink("0 7 Q 3 6 8 7", 1.85)
        }
        Shout => {
            p.ink("-7 -5 1 -1 M 4 -1 10 -5", 2.15);
            dot(p, -1., 1.7);
            dot(p, 7.5, 1.45);
            p.ink("-3 8 Q 1 5 8 7", 2.01)
        }
        Clench | Grit => {
            if look == Clench {
                p.ink("-6 -4 0 0 -5 2 M 4 -2 10 -4", 2.1);
                dot(p, 8., 0.9)
            } else {
                p.ink("-6 -4 1 -1 M 4 -1 11 -4 M -5 1 0 2 M 6 2 10 0", 2.04)
            }
            p.ink(
                if look == Clench {
                    "-3 7 3 6 8 7"
                } else {
                    "-3 8 Q 2 6 8 8"
                },
                1.95,
            );
        }
    }
}
