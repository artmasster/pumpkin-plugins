//! Generation order. Every pattern walks the selection's chunk bounding box;
//! the task drops positions outside the shape. Positions are deterministic so a
//! saved index resumes at the same place.

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Pattern {
    Region,
    Concentric,
    Loop,
    Spiral,
    Csv,
}

impl Pattern {
    pub const NAMES: [&str; 5] = ["region", "concentric", "loop", "spiral", "csv"];

    pub fn parse(s: &str) -> Option<Pattern> {
        Some(match s.to_lowercase().as_str() {
            "region" => Pattern::Region,
            "concentric" => Pattern::Concentric,
            "loop" => Pattern::Loop,
            "spiral" => Pattern::Spiral,
            "csv" => Pattern::Csv,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        Pattern::NAMES[self as usize]
    }
}

pub type Positions = Box<dyn Iterator<Item = (i32, i32)> + Send>;

type Bounds = (i32, i32, i32, i32);

pub fn area((x0, z0, x1, z1): Bounds) -> u64 {
    (i64::from(x1) - i64::from(x0) + 1).max(0) as u64 * (i64::from(z1) - i64::from(z0) + 1).max(0) as u64
}

/// All positions of the pattern over the inclusive chunk box.
pub fn positions(pattern: Pattern, bounds: Bounds, center: (i32, i32), csv: &[(i32, i32)]) -> Positions {
    positions_from(pattern, bounds, center, csv.to_vec(), 0)
}

/// Seek to the committed position without revisiting millions of chunks
/// while the server holds the task lock. The order matches older save files.
pub fn positions_from(pattern: Pattern, bounds: Bounds, center: (i32, i32), csv: Vec<(i32, i32)>, index: u64) -> Positions {
    let (x0, z0, x1, z1) = bounds;
    let height = (z1 - z0 + 1) as u64;
    let total = area(bounds);
    if pattern == Pattern::Csv {
        let skip = index.min(csv.len() as u64) as usize;
        return Box::new(csv.into_iter().skip(skip));
    }
    if index >= total {
        return Box::new(std::iter::empty());
    }
    match pattern {
        Pattern::Loop => Box::new((index..total).map(move |i| (x0 + (i / height) as i32, z0 + (i % height) as i32))),
        Pattern::Region => Box::new((index..total).map(move |i| {
            // A column of 32-wide regions contains width * height positions.
            // Inside the column regions and rows both advance in Z order.
            let column = (x0 + (i / height) as i32) & !31;
            let start = column.max(x0);
            let width = ((column + 31).min(x1) - start + 1) as u64;
            let offset = i - (start - x0) as u64 * height;
            (start + (offset % width) as i32, z0 + (offset / width) as i32)
        })),
        Pattern::Concentric | Pattern::Spiral => {
            let (cx, cz) = center;
            let count = |r: i32| area((x0.max(cx - r), z0.max(cz - r), x1.min(cx + r), z1.min(cz + r)));
            let last = (cx - x0).max(x1 - cx).max(cz - z0).max(z1 - cz);
            let (mut first, mut end) = (0, last);
            while first < end {
                let mid = first + (end - first) / 2;
                if count(mid) <= index {
                    first = mid + 1;
                } else {
                    end = mid;
                }
            }
            let mut remaining = index - count(first - 1);
            let runs = (first..=last).flat_map(move |r| ring(pattern, center, r, bounds));
            Box::new(runs.flatten().flat_map(move |(x, z, dx, dz, len)| {
                let skip = remaining.min(len as u64);
                remaining -= skip;
                (skip as i32..len).map(move |n| (x + n * dx, z + n * dz))
            }))
        }
        Pattern::Csv => unreachable!(),
    }
}

type Run = (i32, i32, i32, i32, i32);

/// Clip each straight run before iterating. A long, narrow selection must
/// not scan an entire square between two calls to the tick budget.
fn ring(pattern: Pattern, (cx, cz): (i32, i32), r: i32, (x0, z0, x1, z1): Bounds) -> [Option<Run>; 4] {
    if r == 0 {
        return [Some((cx, cz, 0, 0, 1)), None, None, None];
    }
    let (l, t, right, b) = (cx - r, cz - r, cx + r, cz + r);
    let row = |z: i32, a: i32, b: i32, step: i32| {
        let (lo, hi) = (a.max(x0), b.min(x1));
        (lo <= hi && (z0..=z1).contains(&z)).then_some((if step == 1 { lo } else { hi }, z, step, 0, hi - lo + 1))
    };
    let col = |x: i32, a: i32, b: i32, step: i32| {
        let (lo, hi) = (a.max(z0), b.min(z1));
        (lo <= hi && (x0..=x1).contains(&x)).then_some((x, if step == 1 { lo } else { hi }, 0, step, hi - lo + 1))
    };
    if pattern == Pattern::Spiral {
        [col(right, t + 1, b, 1), row(b, l, right - 1, -1), col(l, t, b - 1, -1), row(t, l + 1, right, 1)]
    } else {
        [row(t, l, right - 1, 1), col(right, t, b - 1, 1), row(b, l + 1, right, -1), col(l, t + 1, b, -1)]
    }
}

/// Parse `x,z` chunk coordinates (one per line, `#` comments).
pub fn parse_csv(text: &str) -> Vec<(i32, i32)> {
    text.lines()
        .filter_map(|l| {
            let l = l.trim();
            if l.is_empty() || l.starts_with('#') {
                return None;
            }
            let mut it = l.split([',', ';', ' ', '\t']).filter(|s| !s.is_empty());
            let x: i32 = it.next()?.trim().parse().ok()?;
            let z: i32 = it.next()?.trim().parse().ok()?;
            let edge = (crate::args::MAX_BLOCKS / 16.0) as i32;
            ((-edge..edge).contains(&x) && (-edge..edge).contains(&z)).then_some((x, z))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_pattern_covers_the_box_once() {
        let b = (-7, -3, 40, 9);
        let want: HashSet<_> = (b.0..=b.2).flat_map(|x| (b.1..=b.3).map(move |z| (x, z))).collect();
        for p in [Pattern::Loop, Pattern::Region, Pattern::Concentric, Pattern::Spiral] {
            let got: Vec<_> = positions(p, b, (5, 2), &[]).collect();
            assert_eq!(got.len(), want.len(), "{p:?}");
            assert_eq!(got.into_iter().collect::<HashSet<_>>(), want, "{p:?}");
        }
    }

    #[test]
    fn old_saves_keep_their_exact_order() {
        for (bounds, center) in [((-46, -65, 46, 20), (1, -11)), ((-4, -2, 10, 3), (0, 1)), ((-2, -100, -2, 18), (-2, -59)), ((31, 31, 33, 33), (32, 32))] {
            for p in [Pattern::Loop, Pattern::Region, Pattern::Concentric, Pattern::Spiral] {
                let want: Vec<_> = original(p, bounds, center, &[]).collect();
                for at in [0, 1, 2, 7, 25, 31, 32, want.len() / 2, want.len() - 1, want.len()] {
                    let got: Vec<_> = positions_from(p, bounds, center, Vec::new(), at as u64).collect();
                    assert_eq!(got, want.get(at..).unwrap_or_default(), "{p:?} at {at}");
                }
            }
        }
    }

    #[test]
    fn resumes_at_the_end_of_a_large_world() {
        let bounds = (-1_000_000, -1_000_000, 1_000_000, 1_000_000);
        for p in [Pattern::Loop, Pattern::Region, Pattern::Concentric, Pattern::Spiral] {
            assert_eq!(positions_from(p, bounds, (0, 0), Vec::new(), area(bounds) - 3).count(), 3);
        }
    }

    // Reference traversal for checking compatibility with existing task files.
    /// All positions of `pattern` over the inclusive chunk box, `center` in chunks.
    fn original(pattern: Pattern, bounds: (i32, i32, i32, i32), center: (i32, i32), csv: &[(i32, i32)])
        -> Box<dyn Iterator<Item = (i32, i32)> + Send + '_>
    {
        let (x0, z0, x1, z1) = bounds;
        match pattern {
            Pattern::Loop => Box::new((x0..=x1).flat_map(move |x| (z0..=z1).map(move |z| (x, z)))),
            Pattern::Region => Box::new((x0 >> 5..=x1 >> 5).flat_map(move |rx| {
                (z0 >> 5..=z1 >> 5).flat_map(move |rz| {
                    let (ax, bx) = ((rx << 5).max(x0), ((rx << 5) + 31).min(x1));
                    let (az, bz) = ((rz << 5).max(z0), ((rz << 5) + 31).min(z1));
                    (az..=bz).flat_map(move |z| (ax..=bx).map(move |x| (x, z)))
                })
            })),
            Pattern::Concentric => {
                let (cx, cz) = center;
                let rings = (cx - x0).max(x1 - cx).max(cz - z0).max(z1 - cz).max(0);
                Box::new((0..=rings).flat_map(move |r| ring(cx, cz, r)).filter(move |&(x, z)| {
                    x >= x0 && x <= x1 && z >= z0 && z <= z1
                }))
            }
            Pattern::Spiral => {
                let (cx, cz) = center;
                let rings = (cx - x0).max(x1 - cx).max(cz - z0).max(z1 - cz).max(0);
                let side = 2 * i64::from(rings) + 1;
                Box::new(Spiral::new(cx, cz).take((side * side) as usize).filter(move |&(x, z)| {
                    x >= x0 && x <= x1 && z >= z0 && z <= z1
                }))
            }
            Pattern::Csv => Box::new(csv.iter().copied()),
        }
    }

    /// Square ring at distance `r`, walked clockwise as straight runs.
    fn ring(cx: i32, cz: i32, r: i32) -> Box<dyn Iterator<Item = (i32, i32)> + Send> {
        if r == 0 {
            return Box::new(std::iter::once((cx, cz)));
        }
        let (l, t, rr, b) = (cx - r, cz - r, cx + r, cz + r);
        let top = (l..rr).map(move |x| (x, t));
        let right = (t..b).map(move |z| (rr, z));
        let bottom = (l + 1..=rr).rev().map(move |x| (x, b));
        let left = (t + 1..=b).rev().map(move |z| (l, z));
        Box::new(top.chain(right).chain(bottom).chain(left))
    }

    /// Outward square spiral: 1 east, 1 south, 2 west, 2 north, 3 east ...
    struct Spiral {
        pos: (i32, i32),
        dir: usize,
        leg: i32,
        step: i32,
        turns: u8,
        started: bool,
    }

    impl Spiral {
        fn new(x: i32, z: i32) -> Spiral {
            Spiral { pos: (x, z), dir: 0, leg: 1, step: 0, turns: 0, started: false }
        }
    }

    impl Iterator for Spiral {
        type Item = (i32, i32);
        fn next(&mut self) -> Option<(i32, i32)> {
            if !self.started {
                self.started = true;
                return Some(self.pos);
            }
            const DIRS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
            let (dx, dz) = DIRS[self.dir];
            self.pos = (self.pos.0 + dx, self.pos.1 + dz);
            self.step += 1;
            if self.step == self.leg {
                self.step = 0;
                self.dir = (self.dir + 1) % 4;
                self.turns += 1;
                if self.turns == 2 {
                    self.turns = 0;
                    self.leg += 1;
                }
            }
            Some(self.pos)
        }
    }

    #[test]
    fn csv_lines() {
        assert_eq!(parse_csv("-1875000\t0\n1875000,0\n2147483647,1"), vec![(-1875000, 0)]);
        assert_eq!(parse_csv("# x,z\n1,2\n-3; 4\nbad\n"), vec![(1, 2), (-3, 4)]);
    }
}
