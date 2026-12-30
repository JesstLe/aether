use std::collections::BTreeMap;

use crate::congruence::Congruence;

/// Sentinel infinity for the 2N x 2N Antoine Miné Integer Octagon DBM.
/// Uses `i128` arithmetic internally to guarantee ZERO overflow inside DBM closure!
pub const OCT_INF: i128 = 1i128 << 90;

/// Dynamic Arbitrary-Size 2N x 2N Octagon DBM × Congruence Reduced Product State.
///
/// Variable `i` occupies two signed dimensions:
///   - `2*i`     represents `+v_i`
///   - `2*i + 1` represents `-v_i`
/// Matrix entry `m[a][b] = c` encodes the relational inequality:
///   `x_b - x_a <= c`
/// So:
///   - `m[2*i][2*i+1] = c`  encodes `(-v_i) - (+v_i) <= c`  <=>  `-2*v_i <= c`  <=>  `v_i >= ceil(-c/2)`
///   - `m[2*i+1][2*i] = c`  encodes `(+v_i) - (-v_i) <= c`  <=>  ` 2*v_i <= c`  <=>  `v_i <= floor(c/2)`
///   - `m[2*j][2*i]   = c`  encodes `v_i - v_j <= c`
///   - `m[2*j+1][2*i] = c`  encodes `v_i + v_j <= c`
#[derive(Debug, Clone)]
pub struct OctCongState {
    pub names: Vec<String>,
    pub name_to_idx: BTreeMap<String, usize>,
    /// Flat (2N) * (2N) matrix; grows dynamically with ZERO fixed 24-var cap!
    pub m: Vec<i128>,
    pub cong: Vec<Congruence>,
    pub is_bottom: bool,
}

impl Default for OctCongState {
    fn default() -> Self {
        Self::new()
    }
}

impl OctCongState {
    pub fn new() -> Self {
        Self {
            names: Vec::new(),
            name_to_idx: BTreeMap::new(),
            m: Vec::new(),
            cong: Vec::new(),
            is_bottom: false,
        }
    }

    pub fn bottom() -> Self {
        Self {
            names: Vec::new(),
            name_to_idx: BTreeMap::new(),
            m: Vec::new(),
            cong: Vec::new(),
            is_bottom: true,
        }
    }

    #[inline]
    pub fn dim(&self) -> usize {
        self.names.len() * 2
    }

    #[inline]
    fn idx(&self, r: usize, c: usize) -> usize {
        r * self.dim() + c
    }

    pub fn ensure_var(&mut self, name: &str) -> usize {
        if let Some(&id) = self.name_to_idx.get(name) {
            return id;
        }
        let old_n = self.names.len();
        let old_d = old_n * 2;
        let new_n = old_n + 1;
        let new_d = new_n * 2;
        let mut new_m = vec![OCT_INF; new_d * new_d];
        for r in 0..old_d {
            for c in 0..old_d {
                new_m[r * new_d + c] = self.m[r * old_d + c];
            }
        }
        for i in 0..new_d {
            new_m[i * new_d + i] = 0;
        }
        self.m = new_m;
        self.names.push(name.to_string());
        self.name_to_idx.insert(name.to_string(), old_n);
        self.cong.push(Congruence::TOP);
        old_n
    }

    pub fn find_var(&self, name: &str) -> Option<usize> {
        self.name_to_idx.get(name).copied()
    }

    /// Sound `forget`: removes all relational & congruence constraints on `name`
    /// while preserving all constraints among remaining variables (requires closed DBM first).
    pub fn forget(&mut self, name: &str) {
        if self.is_bottom {
            return;
        }
        self.close();
        if let Some(v) = self.find_var(name) {
            let d = self.dim();
            let p = 2 * v;
            let n = 2 * v + 1;
            for k in 0..d {
                self.m[p * d + k] = if k == p { 0 } else { OCT_INF };
                self.m[n * d + k] = if k == n { 0 } else { OCT_INF };
                self.m[k * d + p] = if k == p { 0 } else { OCT_INF };
                self.m[k * d + n] = if k == n { 0 } else { OCT_INF };
            }
            self.cong[v] = Congruence::TOP;
        }
    }

    fn set_min(&mut self, r: usize, c: usize, val: i128) {
        if self.is_bottom {
            return;
        }
        let i = self.idx(r, c);
        if val < self.m[i] {
            self.m[i] = val;
        }
        // Maintain coherent symmetry: m[c^1][r^1] = m[r][c]
        let j = self.idx(c ^ 1, r ^ 1);
        if val < self.m[j] {
            self.m[j] = val;
        }
    }

    /// Antoine Miné Floyd-Warshall Strong Closure + Integer Tightening + Reduced Product with Congruence!
    pub fn close(&mut self) {
        if self.is_bottom {
            return;
        }
        let d = self.dim();
        if d == 0 {
            return;
        }

        // 1. Floyd-Warshall shortest paths
        for k in 0..d {
            for i in 0..d {
                let mik = self.m[i * d + k];
                if mik >= OCT_INF {
                    continue;
                }
                for j in 0..d {
                    let mkj = self.m[k * d + j];
                    if mkj >= OCT_INF {
                        continue;
                    }
                    let sum = mik + mkj;
                    let idx = i * d + j;
                    if sum < self.m[idx] {
                        self.m[idx] = sum;
                    }
                }
            }
        }

        // 2. Integer tightening on unary bounds: floor(m[i][i^1] / 2) * 2
        for i in 0..d {
            let diag = self.m[i * d + i];
            if diag < 0 {
                self.is_bottom = true;
                return;
            }
            self.m[i * d + i] = 0;
            let opp = i ^ 1;
            let v = self.m[i * d + opp];
            if v < OCT_INF {
                let tightened = v.div_euclid(2) * 2;
                self.m[i * d + opp] = tightened;
            }
        }

        // 3. Strengthening step: m[i][j] = min(m[i][j], (m[i][i^1] + m[j^1][j]) / 2)
        for i in 0..d {
            let ui = self.m[i * d + (i ^ 1)];
            if ui >= OCT_INF {
                continue;
            }
            for j in 0..d {
                let uj = self.m[(j ^ 1) * d + j];
                if uj >= OCT_INF {
                    continue;
                }
                let s = (ui + uj).div_euclid(2);
                let idx = i * d + j;
                if s < self.m[idx] {
                    self.m[idx] = s;
                }
            }
        }

        // 4. Consistency check
        for i in 0..d {
            if self.m[i * d + i] < 0 {
                self.is_bottom = true;
                return;
            }
        }

        // 5. Reduced Product step: Octagon <-> Congruence mutual tightening!
        let n = self.names.len();
        let mut changed = false;
        for v in 0..n {
            let lo = self.get_lo_idx(v);
            let hi = self.get_hi_idx(v);
            // Octagon -> Congruence: if singleton [c, c], refine congruence to 0Z + c
            if let (Some(l), Some(h)) = (lo, hi) {
                if l > h {
                    self.is_bottom = true;
                    return;
                }
                if l == h {
                    let c = self.cong[v].meet(Congruence::constant(l));
                    if c.is_bottom() {
                        self.is_bottom = true;
                        return;
                    }
                    self.cong[v] = c;
                }
            }
            // Congruence -> Octagon: snap lo up and hi down to nearest congruent value
            match self.cong[v].tighten_bounds(lo, hi) {
                None => {
                    self.is_bottom = true;
                    return;
                }
                Some((nlo, nhi)) => {
                    if let Some(nl) = nlo {
                        if lo.is_none_or(|old| nl > old) {
                            self.set_min(2 * v, 2 * v + 1, -2 * (nl as i128));
                            changed = true;
                        }
                    }
                    if let Some(nh) = nhi {
                        if hi.is_none_or(|old| nh < old) {
                            self.set_min(2 * v + 1, 2 * v, 2 * (nh as i128));
                            changed = true;
                        }
                    }
                }
            }
        }
        if changed {
            // Re-propagate tightened unary bounds once
            for k in 0..d {
                for i in 0..d {
                    let mik = self.m[i * d + k];
                    if mik >= OCT_INF {
                        continue;
                    }
                    for j in 0..d {
                        let mkj = self.m[k * d + j];
                        if mkj < OCT_INF && mik + mkj < self.m[i * d + j] {
                            self.m[i * d + j] = mik + mkj;
                        }
                    }
                }
            }
            for i in 0..d {
                if self.m[i * d + i] < 0 {
                    self.is_bottom = true;
                    return;
                }
            }
        }
    }

    pub fn add_ge(&mut self, name: &str, lo: i64) {
        let v = self.ensure_var(name);
        self.set_min(2 * v, 2 * v + 1, -2 * (lo as i128));
        self.close();
    }

    pub fn add_le(&mut self, name: &str, hi: i64) {
        let v = self.ensure_var(name);
        self.set_min(2 * v + 1, 2 * v, 2 * (hi as i128));
        self.close();
    }

    pub fn add_eq_const(&mut self, name: &str, c: i64) {
        let v = self.ensure_var(name);
        self.set_min(2 * v, 2 * v + 1, -2 * (c as i128));
        self.set_min(2 * v + 1, 2 * v, 2 * (c as i128));
        self.cong[v] = self.cong[v].meet(Congruence::constant(c));
        self.close();
    }

    /// Encodes `a - b <= c`.
    pub fn add_diff(&mut self, a: &str, b: &str, c: i64) {
        let va = self.ensure_var(a);
        let vb = self.ensure_var(b);
        self.set_min(2 * vb, 2 * va, c as i128);
        self.close();
    }

    /// Encodes `a == b + c` (i.e. `a - b <= c` AND `b - a <= -c`).
    pub fn add_eq_offset(&mut self, a: &str, b: &str, c: i64) {
        let va = self.ensure_var(a);
        let vb = self.ensure_var(b);
        self.set_min(2 * vb, 2 * va, c as i128);
        self.set_min(2 * va, 2 * vb, -(c as i128));
        let cb = self.cong[vb].add(Congruence::constant(c));
        self.cong[va] = self.cong[va].meet(cb);
        self.close();
    }

    /// Encodes `a + b <= c`.
    pub fn add_sum_le(&mut self, a: &str, b: &str, c: i64) {
        let va = self.ensure_var(a);
        let vb = self.ensure_var(b);
        self.set_min(2 * vb + 1, 2 * va, c as i128);
        self.close();
    }

    /// Encodes `name = name + delta` soundly without forgetting relational links!
    pub fn assign_increment(&mut self, name: &str, delta: i64) {
        if self.is_bottom {
            return;
        }
        let v = self.ensure_var(name);
        let d = self.dim();
        let p = 2 * v;
        let n = 2 * v + 1;
        let dk = delta as i128;
        // If x' = x + dk:
        //   x' - y <= c + dk   (row y, col +x increases by dk)
        //   y - x' <= c - dk   (row +x, col y decreases by dk)
        //   -x' - y <= c - dk  (row y, col -x decreases by dk)
        //   y + x' <= c + dk   (row -x, col y increases by dk)
        //   2x' <= 2x + 2dk    (m[-x][+x] increases by 2dk)
        //   -2x' <= -2x - 2dk  (m[+x][-x] decreases by 2dk)
        for k in 0..d {
            if k == p || k == n {
                continue;
            }
            if self.m[k * d + p] < OCT_INF {
                self.m[k * d + p] += dk;
            }
            if self.m[p * d + k] < OCT_INF {
                self.m[p * d + k] -= dk;
            }
            if self.m[k * d + n] < OCT_INF {
                self.m[k * d + n] -= dk;
            }
            if self.m[n * d + k] < OCT_INF {
                self.m[n * d + k] += dk;
            }
        }
        if self.m[n * d + p] < OCT_INF {
            self.m[n * d + p] += 2 * dk;
        }
        if self.m[p * d + n] < OCT_INF {
            self.m[p * d + n] -= 2 * dk;
        }
        self.cong[v] = self.cong[v].add(Congruence::constant(delta));
        self.close();
    }

    pub fn add_congruence(&mut self, name: &str, c: Congruence) {
        let v = self.ensure_var(name);
        self.cong[v] = self.cong[v].meet(c);
        self.close();
    }

    pub fn get_lo_idx(&self, v: usize) -> Option<i64> {
        let d = self.dim();
        let val = self.m[(2 * v) * d + (2 * v + 1)];
        if val >= OCT_INF {
            None
        } else {
            let lo = (-val).div_euclid(2);
            Some(lo.clamp(i64::MIN as i128, i64::MAX as i128) as i64)
        }
    }

    pub fn get_hi_idx(&self, v: usize) -> Option<i64> {
        let d = self.dim();
        let val = self.m[(2 * v + 1) * d + (2 * v)];
        if val >= OCT_INF {
            None
        } else {
            let hi = val.div_euclid(2);
            Some(hi.clamp(i64::MIN as i128, i64::MAX as i128) as i64)
        }
    }

    pub fn get_bounds(&self, name: &str) -> (Option<i64>, Option<i64>) {
        if let Some(v) = self.find_var(name) {
            (self.get_lo_idx(v), self.get_hi_idx(v))
        } else {
            (None, None)
        }
    }

    pub fn get_congruence(&self, name: &str) -> Congruence {
        if let Some(v) = self.find_var(name) {
            self.cong[v]
        } else {
            Congruence::TOP
        }
    }

    pub fn proves_ge(&self, name: &str, lo: i64) -> bool {
        if self.is_bottom {
            return true;
        }
        self.get_bounds(name).0.is_some_and(|l| l >= lo)
    }

    pub fn proves_le(&self, name: &str, hi: i64) -> bool {
        if self.is_bottom {
            return true;
        }
        self.get_bounds(name).1.is_some_and(|h| h <= hi)
    }

    /// Proves `a - b <= c`.
    pub fn proves_diff(&self, a: &str, b: &str, c: i64) -> bool {
        if self.is_bottom {
            return true;
        }
        if let (Some(va), Some(vb)) = (self.find_var(a), self.find_var(b)) {
            let d = self.dim();
            self.m[(2 * vb) * d + (2 * va)] <= c as i128
        } else {
            false
        }
    }

    /// Proves `name != 0` via EITHER Octagon (`name >= 1` or `name <= -1`) OR Congruence (`odd`, etc.)!
    pub fn proves_nonzero(&self, name: &str) -> bool {
        if self.is_bottom {
            return true;
        }
        if self.proves_ge(name, 1) || self.proves_le(name, -1) {
            return true;
        }
        self.get_congruence(name).proves_nonzero()
    }

    /// Least upper bound (Join `⊔`) of two abstract states across aligned variable sets.
    pub fn join(&self, other: &Self) -> Self {
        if self.is_bottom {
            return other.clone();
        }
        if other.is_bottom {
            return self.clone();
        }
        let mut a = self.clone();
        let mut b = other.clone();
        a.close();
        b.close();
        // Align variables
        let mut all_names: Vec<String> = a.names.clone();
        for n in &b.names {
            if !a.name_to_idx.contains_key(n) {
                all_names.push(n.clone());
            }
        }
        let mut res = OctCongState::new();
        for n in &all_names {
            res.ensure_var(n);
            a.ensure_var(n);
            b.ensure_var(n);
        }
        let d = res.dim();
        for i in 0..d {
            for j in 0..d {
                let va = a.m[a.idx_of(&all_names[i / 2], i % 2, &all_names[j / 2], j % 2)];
                let vb = b.m[b.idx_of(&all_names[i / 2], i % 2, &all_names[j / 2], j % 2)];
                res.m[i * d + j] = va.max(vb);
            }
        }
        for (vi, n) in all_names.iter().enumerate() {
            let ca = a.get_congruence(n);
            let cb = b.get_congruence(n);
            res.cong[vi] = ca.join(cb);
        }
        res
    }

    fn idx_of(&self, n1: &str, p1: usize, n2: &str, p2: usize) -> usize {
        let r = self.name_to_idx[n1] * 2 + p1;
        let c = self.name_to_idx[n2] * 2 + p2;
        r * self.dim() + c
    }

    /// Standard Octagon Widening (`∇`): drops constraints that increased between iterations!
    pub fn widen(&self, next: &Self) -> Self {
        if self.is_bottom {
            return next.clone();
        }
        if next.is_bottom {
            return self.clone();
        }
        let mut a = self.clone();
        let mut b = next.clone();
        let mut all_names = a.names.clone();
        for n in &b.names {
            if !a.name_to_idx.contains_key(n) {
                all_names.push(n.clone());
            }
        }
        let mut res = OctCongState::new();
        for n in &all_names {
            res.ensure_var(n);
            a.ensure_var(n);
            b.ensure_var(n);
        }
        let d = res.dim();
        for i in 0..d {
            for j in 0..d {
                let va = a.m[a.idx_of(&all_names[i / 2], i % 2, &all_names[j / 2], j % 2)];
                let vb = b.m[b.idx_of(&all_names[i / 2], i % 2, &all_names[j / 2], j % 2)];
                res.m[i * d + j] = if vb <= va { va } else { OCT_INF };
            }
        }
        for (vi, n) in all_names.iter().enumerate() {
            res.cong[vi] = a.get_congruence(n).join(b.get_congruence(n));
        }
        res
    }

    /// Narrowing (`Δ`): recovers finite bounds from `next` where `self` was `+∞`.
    pub fn narrow(&self, next: &Self) -> Self {
        if self.is_bottom || next.is_bottom {
            return OctCongState::bottom();
        }
        let mut a = self.clone();
        let mut b = next.clone();
        let mut all_names = a.names.clone();
        for n in &b.names {
            if !a.name_to_idx.contains_key(n) {
                all_names.push(n.clone());
            }
        }
        let mut res = OctCongState::new();
        for n in &all_names {
            res.ensure_var(n);
            a.ensure_var(n);
            b.ensure_var(n);
        }
        let d = res.dim();
        for i in 0..d {
            for j in 0..d {
                let va = a.m[a.idx_of(&all_names[i / 2], i % 2, &all_names[j / 2], j % 2)];
                let vb = b.m[b.idx_of(&all_names[i / 2], i % 2, &all_names[j / 2], j % 2)];
                res.m[i * d + j] = if va >= OCT_INF { vb } else { va };
            }
        }
        for (vi, n) in all_names.iter().enumerate() {
            let ca = a.get_congruence(n);
            let cb = b.get_congruence(n);
            res.cong[vi] = if ca.is_top() { cb } else { ca };
        }
        res.close();
        res
    }

    /// Checks whether `self ⊑ other` (fixpoint termination test!).
    pub fn is_subset_of(&self, other: &Self) -> bool {
        if self.is_bottom {
            return true;
        }
        if other.is_bottom {
            return false;
        }
        for n in &other.names {
            let (l1, h1) = self.get_bounds(n);
            let (l2, h2) = other.get_bounds(n);
            if let Some(lo2) = l2 {
                if l1.is_none_or(|lo1| lo1 < lo2) {
                    return false;
                }
            }
            if let Some(hi2) = h2 {
                if h1.is_none_or(|hi1| hi1 > hi2) {
                    return false;
                }
            }
        }
        true
    }

    /// **Concrete Counterexample Synthesizer!**
    /// Extracts a concrete integer assignment for relevant variables that satisfies
    /// the current (feasible) negated-contract Octagon × Congruence state!
    pub fn synthesize_counterexample(&self, focus_vars: &[String]) -> Vec<(String, String)> {
        if self.is_bottom {
            return Vec::new();
        }
        let mut st = self.clone();
        st.close();
        if st.is_bottom {
            return Vec::new();
        }
        // Iteratively instantiate each focus variable to a feasible integer respecting
        // both Octagon bounds and Congruence, propagating constraints after each pick!
        let mut model = Vec::new();
        for name in focus_vars {
            if st.find_var(name).is_none() {
                model.push((name.clone(), "0".to_string()));
                continue;
            }
            let (lo, hi) = st.get_bounds(name);
            let cong = st.get_congruence(name);
            let pick = match (lo, hi) {
                (Some(l), Some(h)) => {
                    if l <= 0 && 0 <= h {
                        0
                    } else if l > 0 {
                        l
                    } else {
                        h
                    }
                }
                (Some(l), None) => {
                    if l <= 0 {
                        0
                    } else {
                        l
                    }
                }
                (None, Some(h)) => {
                    if h >= 0 {
                        0
                    } else {
                        h
                    }
                }
                (None, None) => 0,
            };
            // Adjust pick to satisfy congruence if needed
            let pick = match cong {
                Congruence::Cong { a: 0, b } => b,
                Congruence::Cong { a, b } if a > 1 => {
                    let ai = a as i64;
                    let r = (pick - b).rem_euclid(ai);
                    let cand = if r == 0 { pick } else { pick + (ai - r) };
                    if hi.is_some_and(|h| cand > h) {
                        cand - ai
                    } else {
                        cand
                    }
                }
                _ => pick,
            };
            st.add_eq_const(name, pick);
            model.push((name.clone(), pick.to_string()));
        }
        model
    }

    /// Format human-readable facts for LSP hover / proof certificates.
    pub fn describe_var(&self, name: &str) -> Option<String> {
        let (lo, hi) = self.get_bounds(name);
        let cong = self.get_congruence(name);
        if lo.is_none() && hi.is_none() && cong.is_top() {
            return None;
        }
        let lo_s = lo.map(|v| v.to_string()).unwrap_or_else(|| "-∞".into());
        let hi_s = hi.map(|v| v.to_string()).unwrap_or_else(|| "+∞".into());
        if cong.is_top() || matches!(cong, Congruence::Cong { a: 0, .. }) {
            Some(format!("[{lo_s}, {hi_s}]"))
        } else {
            Some(format!("[{lo_s}, {hi_s}] ∩ {cong}"))
        }
    }
}
