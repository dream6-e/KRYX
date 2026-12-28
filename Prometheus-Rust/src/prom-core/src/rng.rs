// deterministic rng. output differs from the lua reference per seed (different
// generator), which is fine; same seed + input inside rust is stable.

use rand::{RngCore, SeedableRng};
use rand_chacha::ChaCha8Rng;

pub struct Rng {
    inner: ChaCha8Rng,
}

impl Rng {
    pub fn new(seed: i64) -> Rng {
        let s = if seed > 0 {
            seed as u64
        } else {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(1)
        };
        Rng {
            inner: ChaCha8Rng::seed_from_u64(s),
        }
    }

    pub fn from_entropy() -> Rng {
        Rng::new(0)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.inner.next_u64()
    }

    // math.random()
    pub fn f(&mut self) -> f64 {
        (self.inner.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    // math.random(a, b) inclusive
    pub fn range(&mut self, a: i64, b: i64) -> i64 {
        assert!(a <= b, "bad argument #2 to 'random' (interval is empty)");
        let span = (b - a) as u64 + 1;
        if span == 0 {
            return self.inner.next_u64() as i64;
        }
        a + (self.inner.next_u64() % span) as i64
    }

    pub fn below(&mut self, n: usize) -> usize {
        (self.inner.next_u64() % n as u64) as usize
    }

    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        if v.len() < 2 {
            return;
        }
        for i in (2..=v.len()).rev() {
            let j = self.range(1, i as i64) as usize - 1;
            v.swap(i - 1, j);
        }
    }

    pub fn shuffled<T: Clone>(&mut self, v: &[T]) -> Vec<T> {
        let mut out = v.to_vec();
        self.shuffle(&mut out);
        out
    }
}
