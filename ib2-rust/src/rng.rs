//! .NET `System.Random` (compatibility mode) reimplementation.
//!
//! IronBrew calls `new Random()` in 14 places, which makes its output
//! non-deterministic. This port keeps the same *distribution and call
//! sequence* but the generator is seeded, so two runs with the same seed
//! produce byte-identical output — which is what makes a 1:1 diff test
//! possible at all.
//!
//! Knockout reference values (`new Random(12345)`, `Next(0,256)` x12):
//! `17 17 198 130 204 211 42 188 66 129 58 99`
//! (`new Random(777)`, `Next(35,50)` x12): `44 47 48 41 35 43 35 38 36 46 45 36`

pub struct DotNetRandom {
    seed_array: [i32; 56],
    inext: usize,
    inextp: usize,
}

const MBIG: i32 = i32::MAX;
const MSEED: i32 = 161803398;

impl DotNetRandom {
    pub fn new(seed: i32) -> Self {
        let mut seed_array = [0i32; 56];
        let subtraction = if seed == i32::MIN { i32::MAX } else { seed.abs() };
        let mut mj = MSEED - subtraction;
        seed_array[55] = mj;
        let mut mk = 1;
        for i in 1..55usize {
            let ii = (21 * i) % 55;
            seed_array[ii] = mk;
            mk = mj - mk;
            if mk < 0 {
                mk += MBIG;
            }
            mj = seed_array[ii];
        }
        for _ in 1..5 {
            for i in 1..56usize {
                seed_array[i] -= seed_array[1 + (i + 30) % 55];
                if seed_array[i] < 0 {
                    seed_array[i] += MBIG;
                }
            }
        }
        // BCL: `_inext = 0; _inextp = 21;` then the first `Sample()` does
        // `_inext++; _inextp++;` — the wrap check happens *after* the
        // increment in .NET, so the condition is `>= 56` on the incremented
        // value, not `+1 >= 56` on the current one.
        DotNetRandom {
            seed_array,
            inext: 0,
            inextp: 21,
        }
    }

    /// `Random.Sample()`: uniform in [0, 1).
    pub fn sample(&mut self) -> f64 {
        self.inext += 1;
        self.inextp += 1;
        if self.inext >= 56 {
            self.inext = 1;
        }
        if self.inextp >= 56 {
            self.inextp = 1;
        }
        let mut ret = self.seed_array[self.inext].wrapping_sub(self.seed_array[self.inextp]);
        if ret == MBIG {
            ret -= 1;
        }
        if ret < 0 {
            ret = ret.wrapping_add(MBIG);
        }
        self.seed_array[self.inext] = ret;
        ret as f64 * (1.0 / MBIG as f64)
    }

    /// `Random.Next(maxValue)`
    pub fn next(&mut self, max_value: i32) -> i32 {
        if max_value < 0 {
            panic!("Random.Next(maxValue) requires maxValue >= 0");
        }
        (self.sample() * max_value as f64) as i32
    }

    /// `Random.Next(minValue, maxValue)`
    pub fn next_range(&mut self, min_value: i32, max_value: i32) -> i32 {
        let range = max_value as i64 - min_value as i64;
        if range <= i32::MAX as i64 {
            min_value + (self.sample() * range as f64) as i32
        } else {
            // huge-range path of the BCL: 64-bit draw
            let mut result = (self.sample() * range as f64) as i64;
            if result >= range {
                result = range - 1;
            }
            (min_value as i64 + result) as i32
        }
    }
}

/// In-place Fisher-Yates, matching `IEnumerableExtensions.Shuffle`:
/// `for i in 0..n { swap(i, Next(i, n)) }`.
pub fn shuffle<T>(rng: &mut DotNetRandom, list: &mut [T]) {
    let n = list.len();
    for i in 0..n {
        let j = rng.next_range(i as i32, n as i32) as usize;
        list.swap(i, j);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_dotnet_deterministic_ctor() {
        let mut r = DotNetRandom::new(12345);
        let got: Vec<i32> = (0..12).map(|_| r.next(256)).collect();
        assert_eq!(
            got,
            vec![17, 17, 198, 130, 204, 211, 42, 188, 66, 129, 58, 99]
        );

        let mut r = DotNetRandom::new(777);
        let got: Vec<i32> = (0..12).map(|_| r.next_range(35, 50)).collect();
        assert_eq!(got, vec![44, 47, 48, 41, 35, 43, 35, 38, 36, 46, 45, 36]);
    }
}
