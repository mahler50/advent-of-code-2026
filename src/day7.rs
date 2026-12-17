use std::{
    collections::{BTreeMap, HashMap, VecDeque},
    fs, io,
    ops::{Add, Div, Mul, Neg, Sub},
    path::Path,
    sync::LazyLock,
};

use regex::{Captures, Regex};

type Node = usize;
type Pos = (i32, i32);

// The three line shapes, without the shared `<node> is ` prefix.
const IS_AT: &str = r"at (?<x>[+-]?\d+),(?<y>[+-]?\d+)";
const IS_FROM: &str = r"(?<dx>[+-]?\d+),(?<dy>[+-]?\d+) from (?<from>\w+)";
const IS_BETWEEN: &str = r"between (?<a>\w+) and (?<b>\w+)";

// One regex for all three shapes: a single scan per line instead of three.
//
// This must be a `static`, not a `const`. A `const` `LazyLock` is materialised
// at its use site, so using it inside the read loop rebuilt the `LazyLock` on
// every iteration and recompiled every regex for every line: ~2.2s instead of
// ~1ms for the 811 line input.
static LINE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(r"(?<node>\w+) is (?:{IS_AT}|{IS_FROM}|{IS_BETWEEN})")).unwrap()
});

/// A single fact from the input. Every fact can be read in either direction,
/// which is what lets us walk from an `at` anchor outwards:
///
/// * `At` fixes a node outright.
/// * `From` is exact both ways: `node = base + offset` and `base = node - offset`.
/// * `Between` only works forwards during propagation, `node = (a + b) / 2`: with
///   integer division the reverse is ambiguous by one unit, so it is never used
///   backwards here. The exact solver below has no such problem.
#[derive(Debug, Clone, Copy)]
enum Fact {
    At { node: Node, pos: Pos },
    From { node: Node, base: Node, offset: Pos },
    Between { node: Node, a: Node, b: Node },
}

impl Fact {
    /// Every node this fact talks about.
    fn seen(&self) -> [Option<Node>; 3] {
        match *self {
            Fact::At { node, .. } => [Some(node), None, None],
            Fact::From { node, base, .. } => [Some(node), Some(base), None],
            Fact::Between { node, a, b } => [Some(node), Some(a), Some(b)],
        }
    }
}

fn cap_i32(cap: &Captures<'_>, group: &str) -> i32 {
    cap.name(group).unwrap().as_str().parse().unwrap()
}

/// Node names are interned to `Node` indices while parsing, so the graph holds
/// no `String`s and the solver never hashes a name. Every line is kept: a node
/// may be described several times, and disagreement is reported instead of the
/// last line silently winning.
struct Graph<'a> {
    ids: HashMap<&'a str, Node>,
    names: Vec<&'a str>,
    defined: Vec<bool>,
    facts: Vec<Fact>,
    links: Vec<Vec<usize>>,
}

impl<'a> Graph<'a> {
    fn parse(data: &'a str) -> Self {
        let mut graph = Graph {
            ids: HashMap::new(),
            names: Vec::new(),
            defined: Vec::new(),
            facts: Vec::new(),
            links: Vec::new(),
        };

        for line in data.lines() {
            // Unanchored, so `captures` alone is enough - no separate `is_match`.
            let Some(cap) = LINE.captures(line) else {
                continue;
            };
            let node = graph.intern(&cap, "node");
            graph.defined[node] = true;

            let fact = if let Some(x) = cap.name("x") {
                Fact::At {
                    node,
                    pos: (x.as_str().parse().unwrap(), cap_i32(&cap, "y")),
                }
            } else if cap.name("from").is_some() {
                Fact::From {
                    node,
                    base: graph.intern(&cap, "from"),
                    offset: (cap_i32(&cap, "dx"), cap_i32(&cap, "dy")),
                }
            } else {
                Fact::Between {
                    node,
                    a: graph.intern(&cap, "a"),
                    b: graph.intern(&cap, "b"),
                }
            };

            let index = graph.facts.len();
            for u in fact.seen().into_iter().flatten() {
                graph.links[u].push(index);
            }
            graph.facts.push(fact);
        }

        graph
    }

    fn intern(&mut self, cap: &Captures<'a>, group: &str) -> Node {
        let name = cap.name(group).unwrap().as_str();
        if let Some(&id) = self.ids.get(name) {
            return id;
        }
        let id = self.names.len();
        self.ids.insert(name, id);
        self.names.push(name);
        self.defined.push(false);
        self.links.push(Vec::new());
        id
    }

    /// Floods positions out from every `at` anchor until nothing new is
    /// implied. Every fact is reversible except `Between`, so the loop is a
    /// plain worklist: once a node is known, all facts touching it can push
    /// their other nodes.
    fn solve(&self) -> Result<Vec<Option<Pos>>, String> {
        let mut known: Vec<Option<Pos>> = vec![None; self.names.len()];
        let mut queue: VecDeque<Node> = VecDeque::new();

        for fact in &self.facts {
            if let Fact::At { node, pos } = *fact {
                self.assign(&mut known, &mut queue, node, pos)?;
            }
        }

        while let Some(u) = queue.pop_front() {
            let pos = known[u].unwrap();
            for &index in &self.links[u] {
                let fact = self.facts[index];
                let implied: Option<(Node, Pos)> = match fact {
                    Fact::At { .. } => None,
                    Fact::From { node, base, offset } => {
                        if u == node && u != base {
                            Some((base, (pos.0 - offset.0, pos.1 - offset.1)))
                        } else if u == base && u != node {
                            Some((node, (pos.0 + offset.0, pos.1 + offset.1)))
                        } else {
                            None
                        }
                    }
                    Fact::Between { node, a, b } => {
                        // Only forwards, and only when the midpoint really is a
                        // grid point: an odd sum means the answer is x.5, which
                        // a `Pos` cannot hold. Leave that to the exact solver
                        // instead of truncating it to a wrong coordinate.
                        let other = match u {
                            u if u == node => None,
                            u if u == a => Some(b),
                            u if u == b => Some(a),
                            _ => None,
                        };
                        match other.and_then(|o| known[o].map(|p| (o, p))) {
                            Some((_, other_pos)) => {
                                let sums = (pos.0 + other_pos.0, pos.1 + other_pos.1);
                                (sums.0 % 2 == 0 && sums.1 % 2 == 0)
                                    .then_some((node, (sums.0 / 2, sums.1 / 2)))
                            }
                            None => None,
                        }
                    }
                };

                if let Some((node, pos)) = implied {
                    self.assign(&mut known, &mut queue, node, pos)?;
                }
            }
        }

        Ok(known)
    }

    fn assign(
        &self,
        known: &mut [Option<Pos>],
        queue: &mut VecDeque<Node>,
        node: Node,
        pos: Pos,
    ) -> Result<(), String> {
        match known[node] {
            Some(prev) if prev != pos => Err(format!(
                "`{}` is at ({}, {}) and at ({}, {})",
                self.names[node], prev.0, prev.1, pos.0, pos.1
            )),
            Some(_) => Ok(()),
            None => {
                known[node] = Some(pos);
                queue.push_back(node);
                Ok(())
            }
        }
    }

    fn locate(&self, target: &str) -> Result<Pos, String> {
        let id = *self
            .ids
            .get(target)
            .ok_or_else(|| format!("`{target}` does not appear in the input"))?;

        // Fast path: propagation settles everything reachable forwards from an
        // `at` anchor and reports any contradiction it walks into.
        let known = self.solve()?;
        if let Some(pos) = known[id] {
            return Ok(pos);
        }

        // Everything else is pinned only by facts acting together, which a
        // forward walk cannot use: solve the whole system instead.
        self.exact(id)
    }

    /// Reduces every fact, returning one witness solution (all still-free
    /// variables at zero) and the reduced rows that describe the whole family.
    fn algebra(&self) -> (Vec<Rat>, Reduced) {
        let ncols = 2 * self.names.len();
        let eqs = equations(&self.facts);
        let reduced = reduce(eqs.clone(), ncols);

        // Row operations preserve solutions, so the witness must satisfy every
        // original fact - including the ones propagation never reached.
        let mut witness = vec![Rat::ZERO; ncols];
        for (col, pivot) in reduced.col_pivot.iter().enumerate() {
            if let Some(row) = *pivot {
                witness[col] = reduced.rows[row].rhs;
            }
        }
        if reduced.contradictions == 0 {
            debug_assert!(eqs.iter().all(|row| {
                row.coeffs
                    .iter()
                    .fold(Rat::ZERO, |sum, (&col, &coef)| sum + coef * witness[col])
                    == row.rhs
            }));
        }

        (witness, reduced)
    }

    /// Solves every fact at once with exact Gauss-Jordan elimination.
    ///
    /// This is what propagation is missing: facts that only pin each other
    /// (a midpoint reachable through its own children, a node described from
    /// two directions, an anchor sitting at the far end of a chain). It also
    /// decides, rather than guesses, whether the input is contradictory and
    /// which coordinates - if any - are still free.
    fn exact(&self, id: Node) -> Result<Pos, String> {
        let target = self.names[id];
        let failed = |reason: String| format!("cannot determine `{target}`: {reason}");

        let (_, reduced) = self.algebra();

        if reduced.contradictions > 0 {
            return Err(failed(format!(
                "the facts contradict each other, {} equation(s) cannot be satisfied",
                reduced.contradictions
            )));
        }

        let (x, mut loose) = reduced.value(2 * id);
        let (y, loose_y) = reduced.value(2 * id + 1);
        loose.extend(loose_y);

        let (Some(x), Some(y)) = (x, y) else {
            loose.retain(|&col| self.names[col / 2] != target);
            loose.sort_unstable();
            loose.dedup();

            if loose.is_empty() {
                return Err(failed("no fact in the input pins its position".to_string()));
            }

            let (mut defined, mut undefined) = (Vec::new(), Vec::new());
            for col in loose {
                let name = self.names[col / 2];
                if self.ids.get(name).is_some_and(|&node| self.defined[node]) {
                    defined.push(name);
                } else {
                    undefined.push(name);
                }
            }
            let mut reasons = Vec::new();
            if !defined.is_empty() {
                reasons.push(format!("it hangs off {}, which nothing anchors", list(&defined)));
            }
            if !undefined.is_empty() {
                reasons.push(format!("it hangs off {}, which no fact defines", list(&undefined)));
            }
            return Err(failed(reasons.join("; ")));
        };

        match (x.whole(), y.whole()) {
            (Some(x), Some(y)) => Ok((x, y)),
            _ => Err(failed(format!(
                "the facts pin it to ({x}, {y}), which is not a grid point"
            ))),
        }
    }
}

// ---------------------------------------------------------------------------
// Exact linear solver
// ---------------------------------------------------------------------------
//
// Propagation can only apply a fact once the facts feeding it are known, so it
// stalls whenever a body of facts is pinned only *jointly*: a midpoint reachable
// through its own children, a node described from two directions, an anchor at
// the far end of a chain. Every fact is really an affine equation over Q:
//
//   `A is at x,y`           ->  A = (x, y)
//   `B is dx,dy from A`     ->  B - A = (dx, dy)
//   `C is between A and B`  ->  2C - A - B = 0
//
// Gauss-Jordan solves them all at once. The reduced rows then say whether the
// input is contradictory, which coordinates are pinned, and exactly which
// still-free names a target depends on. It gives every fact in both directions
// for free, so the truncating ambiguity of an integer midpoint disappears.

/// Exact rational, always in lowest terms with a positive denominator.
///
/// The only division any fact implies is the `/2` of a midpoint, so
/// denominators stay powers of two; measured over the 811 line input no
/// intermediate value exceeds 21 bits. `i128` leaves plenty of headroom.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Rat {
    num: i128,
    den: i128,
}

fn gcd(mut a: i128, mut b: i128) -> i128 {
    (a, b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl Rat {
    const ZERO: Rat = Rat { num: 0, den: 1 };
    const ONE: Rat = Rat { num: 1, den: 1 };

    fn new(num: i128, den: i128) -> Self {
        assert!(den != 0, "division by zero in the linear solve");
        let (num, den) = if den < 0 { (-num, -den) } else { (num, den) };
        let g = gcd(num, den);
        Rat {
            num: num / g,
            den: den / g,
        }
    }

    fn from_i32(value: i32) -> Self {
        Rat {
            num: i128::from(value),
            den: 1,
        }
    }

    fn is_zero(self) -> bool {
        self.num == 0
    }

    /// `Some` only when the value is a whole number that fits in a coordinate.
    fn whole(self) -> Option<i32> {
        (self.den == 1).then(|| i32::try_from(self.num).ok()).flatten()
    }
}

impl Add for Rat {
    type Output = Rat;

    fn add(self, other: Rat) -> Rat {
        Rat::new(
            self.num * other.den + other.num * self.den,
            self.den * other.den,
        )
    }
}

impl Sub for Rat {
    type Output = Rat;

    fn sub(self, other: Rat) -> Rat {
        Rat::new(
            self.num * other.den - other.num * self.den,
            self.den * other.den,
        )
    }
}

impl Mul for Rat {
    type Output = Rat;

    fn mul(self, other: Rat) -> Rat {
        Rat::new(self.num * other.num, self.den * other.den)
    }
}

impl Div for Rat {
    type Output = Rat;

    fn div(self, other: Rat) -> Rat {
        Rat::new(self.num * other.den, self.den * other.num)
    }
}

impl Neg for Rat {
    type Output = Rat;

    fn neg(self) -> Rat {
        Rat {
            num: -self.num,
            den: self.den,
        }
    }
}

impl std::fmt::Display for Rat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.den {
            1 => write!(f, "{}", self.num),
            _ => write!(f, "{}/{}", self.num, self.den),
        }
    }
}

/// One equation, `sum(coeffs[col] * x[col]) = rhs`, sparse by column. Rows stay
/// tiny: three terms per fact, and this input fills in very little.
#[derive(Debug, Clone, Default)]
struct Row {
    coeffs: BTreeMap<usize, Rat>,
    rhs: Rat,
}

impl Row {
    fn new(rhs: i32) -> Self {
        Row {
            coeffs: BTreeMap::new(),
            rhs: Rat::from_i32(rhs),
        }
    }

    fn with(mut self, col: usize, coefficient: Rat) -> Self {
        self.coeffs.insert(col, coefficient);
        self
    }

    /// `self -= factor * pivot`
    fn subtract(&mut self, pivot: &Row, factor: Rat) {
        for (col, &coefficient) in &pivot.coeffs {
            let updated =
                self.coeffs.get(col).copied().unwrap_or(Rat::ZERO) - factor * coefficient;
            if updated.is_zero() {
                self.coeffs.remove(col);
            } else {
                self.coeffs.insert(*col, updated);
            }
        }
        self.rhs = self.rhs - factor * pivot.rhs;
    }

    fn scale(&mut self, factor: Rat) {
        for coefficient in self.coeffs.values_mut() {
            *coefficient = *coefficient * factor;
        }
        self.rhs = self.rhs * factor;
    }
}

/// Translate every fact into two equations, one per axis; x and y never mix.
fn equations(facts: &[Fact]) -> Vec<Row> {
    let two = Rat::from_i32(2);
    let mut rows = Vec::with_capacity(2 * facts.len());

    for fact in facts {
        match *fact {
            Fact::At { node, pos } => {
                rows.push(Row::new(pos.0).with(2 * node, Rat::ONE));
                rows.push(Row::new(pos.1).with(2 * node + 1, Rat::ONE));
            }
            Fact::From { node, base, offset } => {
                rows.push(
                    Row::new(offset.0)
                        .with(2 * node, Rat::ONE)
                        .with(2 * base, -Rat::ONE),
                );
                rows.push(
                    Row::new(offset.1)
                        .with(2 * node + 1, Rat::ONE)
                        .with(2 * base + 1, -Rat::ONE),
                );
            }
            Fact::Between { node, a, b } => {
                rows.push(
                    Row::new(0)
                        .with(2 * node, two)
                        .with(2 * a, -Rat::ONE)
                        .with(2 * b, -Rat::ONE),
                );
                rows.push(
                    Row::new(0)
                        .with(2 * node + 1, two)
                        .with(2 * a + 1, -Rat::ONE)
                        .with(2 * b + 1, -Rat::ONE),
                );
            }
        }
    }

    rows
}

struct Reduced {
    rows: Vec<Row>,
    col_pivot: Vec<Option<usize>>,
    contradictions: usize,
}

impl Reduced {
    /// The unique value of `col` when the facts pin it, plus the columns it is
    /// still free to move with when they do not.
    fn value(&self, col: usize) -> (Option<Rat>, Vec<usize>) {
        let Some(row) = self.col_pivot[col] else {
            return (None, vec![col]);
        };
        let row = &self.rows[row];
        if row.coeffs.len() == 1 {
            (Some(row.rhs), Vec::new())
        } else {
            let loose = row
                .coeffs
                .keys()
                .copied()
                .filter(|&other| other != col)
                .collect();
            (None, loose)
        }
    }
}

/// Sparse Gauss-Jordan down to reduced row echelon form.
fn reduce(mut rows: Vec<Row>, ncols: usize) -> Reduced {
    let mut col_pivot: Vec<Option<usize>> = vec![None; ncols];
    let mut row_pivot: Vec<Option<usize>> = vec![None; rows.len()];
    let mut order: Vec<usize> = Vec::new();

    // Forward pass: cancel every column a pivot is already known for, so each
    // row ends up with one leading column (its pivot) or with nothing at all.
    for index in 0..rows.len() {
        while let Some((&col, &coefficient)) = rows[index].coeffs.iter().next() {
            match col_pivot[col] {
                Some(pivot) => {
                    let factor = coefficient / rows[pivot].coeffs[&col];
                    let pivot_row = rows[pivot].clone();
                    rows[index].subtract(&pivot_row, factor);
                }
                None => {
                    rows[index].scale(Rat::ONE / coefficient);
                    col_pivot[col] = Some(index);
                    row_pivot[index] = Some(col);
                    order.push(index);
                    break;
                }
            }
        }
    }

    let contradictions = rows
        .iter()
        .filter(|row| row.coeffs.is_empty() && !row.rhs.is_zero())
        .count();

    // Backward pass: clear each pivot column from every other row. Walking the
    // pivots in reverse creation order is what makes this correct - fill-in can
    // only ever introduce columns of pivots that are still to be processed.
    for &index in order.iter().rev() {
        let col = row_pivot[index].unwrap();
        let pivot_row = rows[index].clone();
        for (other, row) in rows.iter_mut().enumerate() {
            if other == index {
                continue;
            }
            if let Some(&factor) = row.coeffs.get(&col) {
                row.subtract(&pivot_row, factor);
            }
        }
    }

    debug_assert!(order.iter().all(|&index| {
        let col = row_pivot[index].unwrap();
        rows[index]
            .coeffs
            .keys()
            .all(|&other| other == col || col_pivot[other].is_none())
    }));

    Reduced {
        rows,
        col_pivot,
        contradictions,
    }
}

fn list(names: &[&str]) -> String {
    let shown = names.len().min(6);
    let mut text = names[..shown].join(", ");
    if shown < names.len() {
        text.push_str(&format!(", and {} more", names.len() - shown));
    }
    text
}

fn locate(data: &str, target: &str) -> Result<Pos, String> {
    Graph::parse(data).locate(target)
}

/// Coordinates of `target`, given the facts in `input`.
pub fn find(input: impl AsRef<Path>, target: &str) -> io::Result<Pos> {
    let data = fs::read_to_string(input)?;
    locate(&data, target).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

pub fn find_the_shovel(input: impl AsRef<Path>) -> io::Result<Pos> {
    find(input, "SHOVEL")
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use crate::day7::{Graph, find, find_the_shovel, locate};

    const SMALL: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn test_small() {
        assert_eq!(Ok((10185, 13797)), locate(SMALL, "SHOVEL"));
    }

    #[test]
    fn test_decoy_dead_ends() {
        // `H` is never defined, so `G` is a decoy: that must be reported, not
        // panicked on, and it must not stop `SHOVEL` from resolving.
        let err = locate(SMALL, "G").unwrap_err();
        assert!(err.contains('H'), "{err}");
    }

    #[test]
    fn test_reversed_facts() {
        // A node described from both ends resolves either way round ...
        let both = "A is at 5,5\nB is +1,0 from A\nA is -1,0 from B\nSHOVEL is +0,+0 from B";
        assert_eq!(Ok((6, 5)), locate(both, "SHOVEL"));

        // ... and `from` is inverted when the child is the only known side,
        // which is the case that used to need a definition "on the left".
        let inverted = "B is +1,0 from A\nA is at 5,5\nSHOVEL is +0,+0 from B";
        assert_eq!(Ok((6, 5)), locate(inverted, "SHOVEL"));
    }

    #[test]
    fn test_contradiction() {
        let err = locate("A is at 0,0\nA is at 1,1\nSHOVEL is +0,+0 from A", "SHOVEL").unwrap_err();
        assert!(err.contains("`A` is at"), "{err}");
    }

    #[test]
    fn test_floating_island() {
        // An unanchored loop must be reported, not looped on forever.
        let err = locate("SHOVEL is +1,0 from A\nA is +1,0 from SHOVEL", "SHOVEL").unwrap_err();
        assert!(err.contains("cannot determine `SHOVEL`"), "{err}");
    }

    #[test]
    fn test_pinned_only_jointly() {
        // Neither fact can be applied forwards: X needs B, B needs X. One pass of
        // substitution (2X = A + B and B - X = 2) is enough.
        let facts = "A is at 0,0\nX is between A and B\nB is +2,+0 from X";
        assert_eq!(Ok((2, 0)), locate(facts, "X"));
    }

    #[test]
    fn test_reversed_midpoint() {
        // A midpoint is exactly invertible over the rationals: X = 2M - A. The
        // propagating path refuses this - integer division would be ambiguous.
        let facts = "A is at 0,0\nM is at 4,4\nM is between A and X";
        assert_eq!(Ok((8, 8)), locate(facts, "X"));
    }

    #[test]
    fn test_off_grid_midpoint() {
        // Pinned, but the only answer is (1/2, 5/2): reported, not truncated.
        let err = locate("A is at 0,0\nB is at 1,5\nX is between A and B", "X").unwrap_err();
        assert!(err.contains("not a grid point"), "{err}");
        assert!(err.contains("1/2"), "{err}");
    }

    #[test]
    fn test_contradiction_only_algebra_sees() {
        // X is the midpoint of (A, B) and of (A, C), so B must equal C - but the
        // last fact moves B. No anchor reaches B or C, so only the elimination
        // can prove the input has no solution at all.
        let facts = "A is at 0,0\nX is between A and B\nX is between A and C\nB is +2,+0 from C";
        let err = locate(facts, "X").unwrap_err();
        assert!(err.contains("contradict"), "{err}");
    }

    #[test]
    fn test_free_names_are_named() {
        // `U` is never defined, so X keeps a free direction; say which.
        let err = locate("A is at 0,0\nX is +1,+1 from U", "X").unwrap_err();
        assert!(err.contains('U'), "{err}");
        assert!(err.contains("no fact defines"), "{err}");
    }

    #[test]
    fn test_both_engines_agree() {
        // The two solvers are independent implementations, so run them over the
        // same input: wherever propagation reaches a node the algebra must agree,
        // and the algebra must reach strictly more (that is the point of it).
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("input/input7.txt");
        let data = std::fs::read_to_string(path).unwrap();
        let graph = Graph::parse(&data);
        let propagated = graph.solve().unwrap();
        let (witness, reduced) = graph.algebra();

        let (mut agree, mut only_algebra, mut free) = (0, 0, 0);
        for (node, name) in graph.names.iter().enumerate() {
            let exact = reduced
                .value(2 * node)
                .0
                .zip(reduced.value(2 * node + 1).0)
                .and_then(|_| {
                    Some((
                        witness[2 * node].whole()?,
                        witness[2 * node + 1].whole()?,
                    ))
                });
            match (propagated[node], exact) {
                (Some(a), Some(b)) => {
                    assert_eq!(a, b, "`{name}`: propagation and algebra disagree");
                    agree += 1;
                }
                (None, Some(_)) => only_algebra += 1,
                (None, None) => free += 1,
                (Some(p), None) => panic!("`{name}`: propagation found {p:?} but algebra did not"),
            }
        }
        println!(
            "agree {agree}, only algebra {only_algebra}, still free {free} of {}",
            graph.names.len()
        );
        assert_eq!(0, reduced.contradictions);
        assert!(only_algebra > 0, "the input should exercise the algebra path");
    }

    #[test]
    fn test() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("input/input7.txt");
        assert_eq!((19959, 11185), find_the_shovel(&path).unwrap());
        println!("SHOVEL = {:?}", find_the_shovel(&path).unwrap());

        // `X` is not reachable forwards from any anchor - it is pinned only by
        // the facts around it, so propagation stalls and the algebra solves it.
        assert_eq!((17537, 13787), find(&path, "X").unwrap());
        println!("X = {:?}", find(&path, "X").unwrap());
    }
}

