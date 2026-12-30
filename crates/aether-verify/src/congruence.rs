use std::fmt;

/// Granger (1989) Congruence Abstract Domain: represents `a * Z + b`.
/// - `Bottom`: empty set (unreachable)
/// - `Cong { a: 0, b }`: singleton `{ b }`
/// - `Cong { a: 1, b: 0 }`: Top `Z` (all integers)
/// - `Cong { a: 2, b: 0 }`: even integers `2Z`
/// - `Cong { a: 2, b: 1 }`: odd integers `2Z + 1` (proves `!= 0` statically!)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Congruence {
    Bottom,
    Cong { a: u64, b: i64 },
}

pub fn gcd_u64(mut x: u64, mut y: u64) -> u64 {
    while y != 0 {
        let t = x % y;
        x = y;
        y = t;
    }
    x
}

impl Congruence {
    pub const TOP: Congruence = Congruence::Cong { a: 1, b: 0 };

    pub fn constant(c: i64) -> Self {
        Congruence::Cong { a: 0, b: c }
    }

    pub fn modulo(modulus: u64, rem: i64) -> Self {
        if modulus == 0 {
            return Congruence::constant(rem);
        }
        let r = rem.rem_euclid(modulus as i64);
        Congruence::Cong { a: modulus, b: r }
    }

    pub fn is_bottom(self) -> bool {
        matches!(self, Congruence::Bottom)
    }

    pub fn is_top(self) -> bool {
        matches!(self, Congruence::Cong { a: 1, .. })
    }

    /// Statically proves `x != 0` purely from congruence!
    /// Example: `2Z + 1` (odd numbers) can NEVER be 0 even if sign is unknown!
    pub fn proves_nonzero(self) -> bool {
        match self {
            Congruence::Bottom => true,
            Congruence::Cong { a: 0, b } => b != 0,
            Congruence::Cong { a, b } => a > 1 && b.rem_euclid(a as i64) != 0,
        }
    }

    /// Statically proves `x` is divisible by `d` (e.g., `2Z` is divisible by 2).
    pub fn proves_divisible_by(self, d: i64) -> bool {
        if d == 0 {
            return false;
        }
        let du = d.unsigned_abs();
        match self {
            Congruence::Bottom => true,
            Congruence::Cong { a: 0, b } => b % d == 0,
            Congruence::Cong { a, b } => a % du == 0 && (b.rem_euclid(du as i64) == 0),
        }
    }

    pub fn join(self, other: Self) -> Self {
        match (self, other) {
            (Congruence::Bottom, x) | (x, Congruence::Bottom) => x,
            (Congruence::Cong { a: a1, b: b1 }, Congruence::Cong { a: a2, b: b2 }) => {
                let diff = b1.abs_diff(b2);
                let g = gcd_u64(gcd_u64(a1, a2), diff);
                if g == 0 {
                    Congruence::constant(b1)
                } else {
                    Congruence::modulo(g, b1)
                }
            }
        }
    }

    pub fn meet(self, other: Self) -> Self {
        match (self, other) {
            (Congruence::Bottom, _) | (_, Congruence::Bottom) => Congruence::Bottom,
            (Congruence::Cong { a: 0, b: c1 }, Congruence::Cong { a: 0, b: c2 }) => {
                if c1 == c2 {
                    Congruence::constant(c1)
                } else {
                    Congruence::Bottom
                }
            }
            (Congruence::Cong { a: 0, b: c }, Congruence::Cong { a, b })
            | (Congruence::Cong { a, b }, Congruence::Cong { a: 0, b: c }) => {
                if (c as i128 - b as i128).rem_euclid(a as i128) == 0 {
                    Congruence::constant(c)
                } else {
                    Congruence::Bottom
                }
            }
            (Congruence::Cong { a: a1, b: b1 }, Congruence::Cong { a: a2, b: b2 }) => {
                let g = gcd_u64(a1, a2);
                if g > 0 && (b1 as i128 - b2 as i128).rem_euclid(g as i128) != 0 {
                    return Congruence::Bottom;
                }
                if a1 >= a2 {
                    Congruence::Cong { a: a1, b: b1 }
                } else {
                    Congruence::Cong { a: a2, b: b2 }
                }
            }
        }
    }

    pub fn add(self, other: Self) -> Self {
        match (self, other) {
            (Congruence::Bottom, _) | (_, Congruence::Bottom) => Congruence::Bottom,
            (Congruence::Cong { a: a1, b: b1 }, Congruence::Cong { a: a2, b: b2 }) => {
                let g = gcd_u64(a1, a2);
                let b = b1.wrapping_add(b2);
                if g == 0 {
                    Congruence::constant(b)
                } else {
                    Congruence::modulo(g, b)
                }
            }
        }
    }

    pub fn sub(self, other: Self) -> Self {
        match (self, other) {
            (Congruence::Bottom, _) | (_, Congruence::Bottom) => Congruence::Bottom,
            (Congruence::Cong { a: a1, b: b1 }, Congruence::Cong { a: a2, b: b2 }) => {
                let g = gcd_u64(a1, a2);
                let b = b1.wrapping_sub(b2);
                if g == 0 {
                    Congruence::constant(b)
                } else {
                    Congruence::modulo(g, b)
                }
            }
        }
    }

    pub fn mul(self, other: Self) -> Self {
        match (self, other) {
            (Congruence::Bottom, _) | (_, Congruence::Bottom) => Congruence::Bottom,
            (Congruence::Cong { a: a1, b: b1 }, Congruence::Cong { a: a2, b: b2 }) => {
                let p1 = a1.saturating_mul(a2);
                let p2 = a1.saturating_mul(b2.unsigned_abs());
                let p3 = a2.saturating_mul(b1.unsigned_abs());
                let g = gcd_u64(gcd_u64(p1, p2), p3);
                let b = b1.wrapping_mul(b2);
                if g == 0 {
                    Congruence::constant(b)
                } else {
                    Congruence::modulo(g, b)
                }
            }
        }
    }

    pub fn shl(self, shift: u32) -> Self {
        if shift >= 63 {
            return Congruence::TOP;
        }
        self.mul(Congruence::constant(1i64 << shift))
    }

    /// Tighten an interval `[lo, hi]` using this congruence (Reduced Product!).
    pub fn tighten_bounds(self, lo: Option<i64>, hi: Option<i64>) -> Option<(Option<i64>, Option<i64>)> {
        match self {
            Congruence::Bottom => None,
            Congruence::Cong { a: 0, b } => {
                if let Some(l) = lo {
                    if b < l {
                        return None;
                    }
                }
                if let Some(h) = hi {
                    if b > h {
                        return None;
                    }
                }
                Some((Some(b), Some(b)))
            }
            Congruence::Cong { a: 1, .. } => Some((lo, hi)),
            Congruence::Cong { a, b } => {
                let ai = a as i128;
                let bi = b as i128;
                let new_lo = lo.map(|l| {
                    let li = l as i128;
                    let r = (li - bi).rem_euclid(ai);
                    let adj = if r == 0 { li } else { li + (ai - r) };
                    adj.clamp(i64::MIN as i128, i64::MAX as i128) as i64
                });
                let new_hi = hi.map(|h| {
                    let hi_i = h as i128;
                    let r = (hi_i - bi).rem_euclid(ai);
                    let adj = hi_i - r;
                    adj.clamp(i64::MIN as i128, i64::MAX as i128) as i64
                });
                if let (Some(l), Some(h)) = (new_lo, new_hi) {
                    if l > h {
                        return None;
                    }
                }
                Some((new_lo, new_hi))
            }
        }
    }
}

impl fmt::Display for Congruence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Congruence::Bottom => write!(f, "⊥"),
            Congruence::Cong { a: 0, b } => write!(f, "{b}"),
            Congruence::Cong { a: 1, .. } => write!(f, "Z"),
            Congruence::Cong { a, b: 0 } => write!(f, "{a}Z"),
            Congruence::Cong { a, b } => write!(f, "{a}Z+{b}"),
        }
    }
}
