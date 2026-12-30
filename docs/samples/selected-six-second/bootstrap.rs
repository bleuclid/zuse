//! Reproduce the archived paired bootstrap. The original report seeded
//! Python's MT19937 with one positive 32-bit integer, then called choices().
use super::*;

pub(crate) struct Draws {
    words: [u32; 624],
    cursor: usize,
}

impl Draws {
    pub(crate) fn new(seed: u32) -> Self {
        let mut words = [0u32; 624];
        words[0] = 19650218;
        for i in 1..624 {
            let x = words[i - 1];
            words[i] = (x ^ (x >> 30))
                .wrapping_mul(1812433253)
                .wrapping_add(i as u32);
        }
        // The two initialization passes mix a one-word key, then the index.
        let mut i = 1;
        for (iterations, multiplier) in [(624, 1664525), (623, 1566083941)] {
            for _ in 0..iterations {
                let x = words[i - 1];
                let mixed = words[i] ^ (x ^ (x >> 30)).wrapping_mul(multiplier);
                words[i] = if iterations == 624 {
                    mixed.wrapping_add(seed)
                } else {
                    mixed.wrapping_sub(i as u32)
                };
                i += 1;
                if i == 624 {
                    words[0] = words[623];
                    i = 1;
                }
            }
        }
        words[0] = 0x80000000;
        Self { words, cursor: 624 }
    }

    fn word(&mut self) -> u32 {
        if self.cursor == 624 {
            for i in 0..624 {
                let pair = (self.words[i] & 0x80000000) | (self.words[(i + 1) % 624] & 0x7fffffff);
                let odd = if pair & 1 == 1 { 0x9908b0df } else { 0 };
                self.words[i] = self.words[(i + 397) % 624] ^ (pair >> 1) ^ odd;
            }
            self.cursor = 0;
        }
        let mut v = self.words[self.cursor];
        self.cursor += 1;
        v ^= v >> 11;
        v ^= (v << 7) & 0x9d2c5680;
        v ^= (v << 15) & 0xefc60000;
        v ^ (v >> 18)
    }

    pub(crate) fn round(&mut self) -> usize {
        // Python draws a 53-bit fraction from two consecutive words.
        let bits = ((self.word() >> 5) as u64) << 26 | (self.word() >> 6) as u64;
        (bits as f64 / 9007199254740992. * 12.) as usize
    }
}

#[test]
fn reference_draws() {
    let mut sampler = Draws::new(30087);
    assert_eq!(
        std::array::from_fn(|_| sampler.round()),
        [7, 6, 9, 10, 11, 4, 2, 5, 10, 11, 8, 4, 1, 3, 10]
    );
}

pub type App = [[f64; 12]; 6];
pub type Scores = [[f64; 15]; 7];

// Sort each arm once. All arms share a draw, including repeated indices.
type Ranks = [[usize; 12]; 6];
fn median_pair(v: &[f64; 12], order: &[usize; 12], counts: &[u8; 12]) -> f64 {
    let mut n = 0;
    let mut low = 0.;
    for &idx in order {
        let next = n + counts[idx];
        if n < 6 && next >= 6 {
            low = v[idx];
        }
        if next >= 7 {
            return (low + v[idx]) / 2.;
        }
        n = next;
    }
    unreachable!("twelve samples per draw")
}
fn calculate(
    values: &[App],
    ranks: &[Ranks],
    mut rng: Option<&mut Draws>,
    winner: usize,
) -> Scores {
    let mut scores = [[0.; 15]; 7];
    for (i, app) in values.iter().enumerate() {
        // Draw once per program, keeping the six arms paired by round.
        let mut counts = [0; 12];
        for j in 0..12 {
            counts[rng.as_mut().map_or(j, |r| r.round())] += 1;
        }
        let m: [f64; 6] = std::array::from_fn(|k| median_pair(&app[k], &ranks[i][k], &counts));
        for j in 0..6 {
            scores[i][j] = m[0] / m[j];
            scores[i][j + 6] = m[j] / m[winner];
        }
        scores[i][12..].copy_from_slice(&[m[2] / m[3], m[3] / m[4], m[2] / m[4]]);
    }
    for col in 0..15 {
        let data: [f64; 6] = std::array::from_fn(|i| scores[i][col]);
        scores[6][col] = geomean(&data);
    }
    scores
}

pub fn compute(values: &[App], winner: usize) -> (Scores, Vec<Scores>) {
    assert_eq!(values.len(), 6);
    let ranks: Vec<Ranks> = values
        .iter()
        .map(|app| {
            app.map(|v| {
                let mut order = std::array::from_fn(|i| i);
                order.sort_unstable_by(|&a, &b| v[a].total_cmp(&v[b]));
                order
            })
        })
        .collect();
    let mut rng = Draws::new(30087);
    (
        calculate(values, &ranks, None, winner),
        (0..5000)
            .map(|_| calculate(values, &ranks, Some(&mut rng), winner))
            .collect(),
    )
}

#[test]
fn repeated_ranks_match_sort() {
    let v = [3., 5., 1., 1., 7., 8., 4., 6., 2., 0., 0., 9.];
    let mut order = std::array::from_fn(|i| i);
    order.sort_unstable_by(|&a, &b| f64::total_cmp(&v[a], &v[b]));
    let mut rng = Draws::new(98);
    for i in 0..10000 {
        let mut counts = [0; 12];
        let mut draw: [f64; 12] = std::array::from_fn(|_| {
            let j = if i < 12 { i } else { rng.round() };
            counts[j] += 1;
            v[j]
        });
        draw.sort_by(f64::total_cmp);
        assert_eq!(median_pair(&v, &order, &counts), (draw[5] + draw[6]) / 2.);
    }
}
