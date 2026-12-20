//! Early lateral reflections and four mutually scattering, damped paths.
//! The dry signal always reaches both ears. No phase-inverted widening.
const MASK: usize = 8191;
pub struct Space {
    mem: Box<[[f32; 6]]>,
    index: usize,
    low: [f32; 4],
    front: [f32; 2],
}
impl Space {
    pub fn new() -> Self {
        Self {
            mem: vec![[0.; 6]; MASK + 1].into_boxed_slice(),
            index: 0,
            low: [0.; 4],
            front: [0.; 2],
        }
    }
    pub fn clear(&mut self) {
        self.mem.fill([0.; 6]);
        self.low = [0.; 4];
        self.front = [0.; 2]
    }
    #[inline(always)]
    pub fn advance(&mut self, input: [f32; 2], darkness: f32, cave: f32, water: f32) -> [f32; 2] {
        let i = self.index;
        let at = |d: usize, c: usize| self.mem[(i + 8192 - d) & MASK][c];
        let open = [
            at(821, 0) * 0.35 + at(1817, 1) * 0.21 + at(3511, 1) * 0.18 + at(6673, 0) * 0.12,
            at(1213, 1) * 0.32 + at(2309, 0) * 0.26 + at(2909, 0) * 0.16 + at(5407, 1) * 0.13,
        ];
        let close = [
            at(413, 0) * 0.33 + at(947, 1) * 0.21 + at(2113, 0) * 0.32,
            at(569, 1) * 0.29 + at(773, 0) * 0.27 + at(1733, 1) * 0.32,
        ];
        let early: [f32; 2] =
            std::array::from_fn(|k| open[k] * (0.82 - cave * 0.55 - water * 0.22) + close[k] * cave);
        let mut path = [at(1489, 2), at(2081, 3), at(2617, 4), at(3539, 5)];
        for k in 0..4 {
            self.low[k] +=
                (0.26 - 0.07 * darkness + 0.16 * cave - 0.09 * water) * (path[k] - self.low[k]);
            path[k] = self.low[k];
        }
        // Orthogonal scattering preserves energy before the absorbent loss.
        let mean = 0.5 * (path[0] + path[1] + path[2] + path[3]);
        let tail = 0.65 + 0.063 * darkness + 0.105 * cave - 0.07 * water;
        for k in 0..2 {
            self.front[k] += (0.35 + 0.11 * cave) * (input[k] - self.front[k]);
            self.mem[i][k] = self.front[k];
        }
        for k in 0..4 {
            self.mem[i][k + 2] = early[k & 1] + (mean - path[k]) * tail;
        }
        self.index = (i + 1) & MASK;
        [
            early[0] + 0.62 * path[0] + 0.47 * path[2],
            early[1] + 0.62 * path[1] + 0.47 * path[3],
        ]
    }
}
