
// The browser field has lamp posts and grave markers. Give the original pathfinder
// precisely the same locations as the bullet and player collision surfaces.
impl Terrain {
    pub fn reset_posts(&mut self) { self.sites.clear(); }
    pub fn post(&mut self, at: V) {
        self.solid(at, 5.5 * crate::UNIT)
    }
    pub fn solid(&mut self,at:V,r:f32) {
        let plane = std::array::from_fn(|i| (V::dir(i as f32 * TAU / PLANES as f32), r));
        self.sites.push(Site { at, kind: 6, angle: 0., size: 1., plane })
    }
}
