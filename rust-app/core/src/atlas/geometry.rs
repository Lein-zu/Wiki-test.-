use std::collections::BTreeMap;

use super::{Point, Shape};

const EPS: f64 = 1e-8;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Metrics {
    pub length: f64,
    pub area: f64,
}

pub fn dist([x, y]: Point, [u, v]: Point) -> f64 {
    (x - u).hypot(y - v)
}

pub fn project(a: Point, b: Point, p: Point) -> Option<Point> {
    let [dx, dy] = [b[0] - a[0], b[1] - a[1]];
    let t = ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy);
    let projected = [a[0] + t * dx, a[1] + t * dy];
    // The minimum edge length is in image pixels, independent of edge length.
    (t > 0.0 && t < 1.0 && dist(a, projected) > EPS && dist(b, projected) > EPS)
        .then_some(projected)
}

fn edges(ring: &[Point]) -> impl Iterator<Item = (Point, Point)> + '_ {
    ring.iter()
        .copied()
        .zip(ring.iter().copied().cycle().skip(1))
}

fn area(ring: &[Point]) -> f64 {
    // Anchor at a vertex and compensate for cancellation on concave outlines.
    let mut sum = 0.0;
    let mut correction = 0.0;
    for (a, b) in edges(ring) {
        let term = cross(ring[0], a, b) - correction;
        let next = sum + term;
        correction = (next - sum) - term;
        sum = next;
    }
    sum.abs() / 2.0
}

pub fn measure(shape: &Shape<String>, points: &BTreeMap<String, Point>, scale: f64) -> Metrics {
    let ring = |ids: &[String]| ids.iter().map(|id| points[id]).collect::<Vec<_>>();
    let mut metrics = Metrics::default();
    match shape {
        Shape::Marker(_) => {}
        Shape::Line(ids) => metrics.length = ring(ids).windows(2).map(|p| dist(p[0], p[1])).sum(),
        Shape::Territory(parts) => {
            for part in parts {
                let outer = ring(&part.outer);
                metrics.area += area(&outer);
                metrics.length += edges(&outer).map(|(a, b)| dist(a, b)).sum::<f64>();
                for hole in &part.holes {
                    let hole = ring(hole);
                    metrics.area -= area(&hole);
                    metrics.length += edges(&hole).map(|(a, b)| dist(a, b)).sum::<f64>();
                }
            }
        }
    }
    metrics.length *= scale;
    metrics.area *= scale * scale;
    metrics
}

fn cross(a: Point, b: Point, c: Point) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

fn intersects(a: Point, b: Point, c: Point, d: Point) -> bool {
    for axis in 0..2 {
        if a[axis].max(b[axis]) + EPS < c[axis].min(d[axis])
            || c[axis].max(d[axis]) + EPS < a[axis].min(b[axis])
        {
            return false;
        }
    }
    let opposite = |u: f64, v: f64| (u <= EPS && v >= -EPS) || (v <= EPS && u >= -EPS);
    opposite(cross(a, b, c), cross(a, b, d)) && opposite(cross(c, d, a), cross(c, d, b))
}

fn inside([x, y]: Point, ring: &[Point]) -> bool {
    edges(ring).fold(false, |inside, (a, b)| {
        inside ^ ((a[1] > y) != (b[1] > y) && x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0])
    })
}

fn cross_rings(a: &[Point], b: &[Point]) -> bool {
    edges(a).any(|(u, v)| edges(b).any(|(x, y)| intersects(u, v, x, y)))
}

fn validate_ring(ring: &[Point]) -> Result<(), &'static str> {
    if ring.len() < 3 || area(ring) <= EPS {
        return Err("A ring needs three distinct vertices and positive area.");
    }
    for (i, (a, b)) in edges(ring).enumerate() {
        if dist(a, b) <= EPS {
            return Err("A ring cannot contain a zero-length edge.");
        }
        let c = ring[(i + 2) % ring.len()];
        if cross(a, b, c).abs() <= EPS
            && (a[0] - b[0]) * (c[0] - b[0]) + (a[1] - b[1]) * (c[1] - b[1]) > EPS
        {
            return Err("A ring cannot double back along an edge.");
        }
    }
    // Sweep by left endpoint. Only edges with overlapping x intervals need
    // the full intersection test. Adjacency refers to original ring order.
    let mut sorted: Vec<_> = edges(ring)
        .enumerate()
        .map(|(i, (a, b))| (a[0].min(b[0]), i, a, b))
        .collect();
    sorted.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    for (index, &(_, i, a, b)) in sorted.iter().enumerate() {
        for &(left, j, c, d) in &sorted[index + 1..] {
            if left > a[0].max(b[0]) + EPS {
                break;
            }
            let gap = i.abs_diff(j);
            if gap != 1 && gap != ring.len() - 1 && intersects(a, b, c, d) {
                return Err("A ring cannot cross or touch itself.");
            }
        }
    }
    Ok(())
}

pub(super) fn validate(
    shape: &Shape<String>,
    points: &BTreeMap<String, Point>,
) -> Result<(), &'static str> {
    let read = |ids: &[String]| ids.iter().map(|id| points[id]).collect::<Vec<_>>();
    match shape {
        Shape::Marker(_) => {}
        Shape::Line(ids) => {
            if ids.len() < 2 || read(ids).windows(2).any(|p| dist(p[0], p[1]) <= EPS) {
                return Err("A polyline needs at least two points and no zero-length segments.");
            }
        }
        Shape::Territory(parts) => {
            if parts.is_empty() {
                return Err("A territory needs at least one part.");
            }
            let polygons = parts
                .iter()
                .map(|p| {
                    (
                        read(&p.outer),
                        p.holes.iter().map(|h| read(h)).collect::<Vec<_>>(),
                    )
                })
                .collect::<Vec<_>>();
            for (i, (outer, holes)) in polygons.iter().enumerate() {
                validate_ring(outer)?;
                for (j, hole) in holes.iter().enumerate() {
                    validate_ring(hole)?;
                    if !inside(hole[0], outer) || cross_rings(hole, outer) {
                        return Err("Holes must lie strictly inside their outer ring.");
                    }
                    if holes[..j].iter().any(|other| {
                        cross_rings(hole, other) || inside(hole[0], other) || inside(other[0], hole)
                    }) {
                        return Err("Holes cannot overlap, touch or nest.");
                    }
                }
                let in_part = |p, outer: &[Point], holes: &[Vec<Point>]| {
                    inside(p, outer) && !holes.iter().any(|h| inside(p, h))
                };
                for (other, other_holes) in &polygons[..i] {
                    if in_part(outer[0], other, other_holes)
                        || in_part(other[0], outer, holes)
                        || std::iter::once(outer).chain(holes).any(|a| {
                            std::iter::once(other)
                                .chain(other_holes)
                                .any(|b| cross_rings(a, b))
                        })
                    {
                        return Err("Territory parts cannot overlap or touch.");
                    }
                }
            }
        }
    }
    Ok(())
}
