use super::*;
impl Game {
    pub(super) fn blast_doors(&mut self, p: V) {
        for door in &mut self.world.doors {
            let mid = door.pivot.to(door.end(), 0.5);
            if (mid - p).len() < 116. {
                door.kick(mid, (mid - p).unit() * 340.);
            }
        }
    }
}
