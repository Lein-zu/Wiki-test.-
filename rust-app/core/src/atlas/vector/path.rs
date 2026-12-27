use super::*;
pub type Matrix = [f64; 6];
pub const IDENTITY: Matrix = [1., 0., 0., 1., 0., 0.];
pub fn map([a, b, c, d, e, f]: Matrix, [x, y]: Point) -> Point {
    [a * x + c * y + e, b * x + d * y + f]
}
pub fn compose([a, b, c, d, e, f]: Matrix, [g, h, i, j, k, l]: Matrix) -> Matrix {
    [
        a * g + c * h,
        b * g + d * h,
        a * i + c * j,
        b * i + d * j,
        a * k + c * l + e,
        b * k + d * l + f,
    ]
}
pub fn inverse(m: Matrix) -> Result<Matrix> {
    let [a, b, c, d, e, f] = m;
    let det = a * d - b * c;
    let hi = ((a + d).hypot(b - c) + (a - d).hypot(b + c)) / 2.;
    let lo = det.abs() / hi;
    if !m.iter().all(|n| n.is_finite()) || !(1e-6..=1e6).contains(&hi) || lo < 1e-6 || hi > lo * 1e8
    {
        return Err("Unstable transform".into());
    }
    Ok([
        d / det,
        -b / det,
        -c / det,
        a / det,
        (c * f - d * e) / det,
        (b * e - a * f) / det,
    ])
}
pub fn transform([x, y]: Point, [u, v]: Point, degrees: f64, [sx, sy]: Point) -> Matrix {
    let (s, c) = degrees.to_radians().sin_cos();
    [
        c * sx,
        s * sx,
        -s * sy,
        c * sy,
        x + u - c * sx * x + s * sy * y,
        y + v - s * sx * x - c * sy * y,
    ]
}
pub fn interpolate(a: Point, b: Point, t: f64) -> Point {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}
pub fn nearest(a: Point, b: Point, p: Point) -> Point {
    let d = [b[0] - a[0], b[1] - a[1]];
    let len = d[0] * d[0] + d[1] * d[1];
    if len == 0. {
        return a;
    }
    interpolate(
        a,
        b,
        (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / len).clamp(0., 1.),
    )
}
fn split([a, b, c, d]: [Point; 4], t: f64) -> ([Point; 4], [Point; 4]) {
    let ab = interpolate(a, b, t);
    let bc = interpolate(b, c, t);
    let cd = interpolate(c, d, t);
    let l = interpolate(ab, bc, t);
    let r = interpolate(bc, cd, t);
    let p = interpolate(l, r, t);
    ([a, ab, l, p], [p, r, cd, d])
}
fn controls(a: &Knot, b: &Knot) -> [Point; 4] {
    [
        a.p,
        a.outgoing.unwrap_or(a.p),
        b.incoming.unwrap_or(b.p),
        b.p,
    ]
}
impl Contour {
    pub fn line(points: Vec<Point>, closed: bool) -> Self {
        Self {
            closed,
            knots: points.into_iter().map(Knot::corner).collect(),
        }
    }
    pub fn ellipse([x, y]: Point, [rx, ry]: Point) -> Self {
        let k = 4. * (2f64.sqrt() - 1.) / 3.;
        let knots = [[1., 0.], [0., 1.], [-1., 0.], [0., -1.]]
            .into_iter()
            .map(|[a, b]| {
                let p = [x + rx * a, y + ry * b];
                Knot {
                    p,
                    incoming: Some([p[0] + k * b * rx, p[1] - k * a * ry]),
                    outgoing: Some([p[0] - k * b * rx, p[1] + k * a * ry]),
                }
            })
            .collect();
        Self {
            closed: true,
            knots,
        }
    }
    pub fn insert(&mut self, i: usize, t: f64) -> Result<()> {
        let n = self.knots.len();
        if i >= n || (!self.closed && i + 1 == n) || !(t > 0. && t < 1.) {
            return Err("Invalid edge parameter".into());
        }
        let j = (i + 1) % n;
        let (a, b) = (&self.knots[i], &self.knots[j]);
        let k = if a.outgoing.is_none() && b.incoming.is_none() {
            Knot::corner(interpolate(a.p, b.p, t))
        } else {
            let (l, r) = split(controls(a, b), t);
            self.knots[i].outgoing = Some(l[1]);
            self.knots[j].incoming = Some(r[2]);
            Knot {
                p: l[3],
                incoming: Some(l[2]),
                outgoing: Some(r[1]),
            }
        };
        self.knots.insert(i + 1, k);
        Ok(())
    }
    pub fn flatten(&self, delta: f64) -> Result<Vec<Point>> {
        if self.knots.len() < 2 || !delta.is_finite() || delta < 0.0001 {
            return Err("Invalid curve or tolerance".into());
        }
        let mut points = Vec::with_capacity(self.knots.len() + 1);
        points.push(self.knots[0].p);
        let mut stack = Vec::new();
        for (a, b) in self
            .knots
            .iter()
            .zip(self.knots.iter().cycle().skip(1))
            .take(self.knots.len() - usize::from(!self.closed))
        {
            if a.outgoing.is_none() && b.incoming.is_none() {
                if points.len() > 500000 {
                    return Err("Curve exceeds point budget".into());
                }
                points.push(b.p);
                continue;
            }
            stack.push((controls(a, b), 0));
            while let Some((curve, depth)) = stack.pop() {
                let [p, u, v, q] = curve;
                if points.len() > 500000 {
                    return Err("Curve exceeds point budget".into());
                }
                if [u, v].iter().all(|&x| dist(x, nearest(p, q, x)) <= delta) {
                    points.push(q)
                } else if depth >= 24 {
                    return Err("Curve tolerance cannot be met".into());
                } else {
                    let (l, r) = split(curve, 0.5);
                    stack.push((r, depth + 1));
                    stack.push((l, depth + 1));
                }
            }
        }
        if self.closed {
            points.pop();
        }
        Ok(points)
    }
}
pub fn inside(p: Point, r: &[Point]) -> bool {
    r.iter()
        .zip(r.iter().cycle().skip(1))
        .fold(false, |v, (a, b)| {
            v ^ ((a[1] > p[1]) != (b[1] > p[1])
                && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0])
        })
}
pub fn simplify(points: &[Point], tolerance: f64) -> Vec<Point> {
    if points.len() < 3 || tolerance <= 0. {
        return points.to_vec();
    }
    let mut keep = vec![false; points.len()];
    let end = points.len() - 1;
    keep[0] = true;
    keep[end] = true;
    let mut stack = vec![(0, end)];
    let mut budget = 2_000_000;
    while let Some((a, b)) = stack.pop() {
        let (mut best, mut at) = (tolerance, a);
        for i in a + 1..b {
            if budget == 0 {
                return points.to_vec();
            }
            budget -= 1;
            let d = dist(points[i], nearest(points[a], points[b], points[i]));
            if d > best {
                best = d;
                at = i
            }
        }
        if at != a {
            keep[at] = true;
            stack.extend([(a, at), (at, b)]);
        }
    }
    points
        .iter()
        .zip(keep)
        .filter_map(|(p, k)| k.then_some(*p))
        .collect()
}
