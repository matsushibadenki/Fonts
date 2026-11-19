//! Measure outline extrema and adjust a glyph in font units.
use crate::{Contour, Error, Glyph, Point, Result, Segment};

pub fn bounds(contours: &[Contour]) -> Option<[Point; 2]> {
    let mut bounds = [[f64::INFINITY; 2], [f64::NEG_INFINITY; 2]];
    for contour in contours
        .iter()
        .filter(|contour| !contour.segments.is_empty())
    {
        let mut start = contour.start;
        for segment in &contour.segments {
            let (end, controls) = match *segment {
                Segment::Line { end } => (end, [None, None]),
                Segment::Quadratic { control, end } => (end, [Some(control), None]),
                Segment::Cubic {
                    control1,
                    control2,
                    end,
                } => (end, [Some(control1), Some(control2)]),
            };
            for axis in 0..2 {
                let p = start[axis];
                let q = end[axis];
                let mut include = |value: f64| {
                    bounds[0][axis] = bounds[0][axis].min(value);
                    bounds[1][axis] = bounds[1][axis].max(value);
                };
                include(p);
                include(q);
                if let Some(first) = controls[0] {
                    let b = first[axis];
                    if let Some(second) = controls[1] {
                        let c = second[axis];
                        let a = -p + 3. * b - 3. * c + q;
                        let d = 2. * (p - 2. * b + c);
                        let e = b - p;
                        let discriminant = d * d - 4. * a * e;
                        let roots = if a == 0. {
                            [-e / d, f64::NAN]
                        } else if discriminant >= 0. {
                            [
                                (-d + discriminant.sqrt()) / (2. * a),
                                (-d - discriminant.sqrt()) / (2. * a),
                            ]
                        } else {
                            [f64::NAN; 2]
                        };
                        for t in roots.into_iter().filter(|&t| t > 0. && t < 1.) {
                            let u = 1. - t;
                            include(
                                u * u * u * p
                                    + 3. * u * u * t * b
                                    + 3. * u * t * t * c
                                    + t * t * t * q,
                            );
                        }
                    } else {
                        let t = (p - b) / (p - 2. * b + q);
                        if t > 0. && t < 1. {
                            let u = 1. - t;
                            include(u * u * p + 2. * u * t * b + t * t * q);
                        }
                    }
                }
            }
            start = end;
        }
    }
    bounds[0][0].is_finite().then_some(bounds)
}

pub fn adjust(glyph: &mut Glyph, left: f64, right: f64, height: f64) -> Result<()> {
    let [min, max] = bounds(&glyph.contours).ok_or(Error::InvalidGeometry)?;
    let old_height = max[1] - min[1];
    let advance = left + (max[0] - min[0]) + right;
    if ![left, right, height]
        .iter()
        .all(|value| value.is_finite() && value.abs() <= 1_000_000.)
        || height <= 0.
        || old_height <= 0.
        || !(0. ..=65535.).contains(&advance)
    {
        return Err(Error::InvalidGeometry);
    }
    let dx = left - min[0];
    let scale = height / old_height;
    let transform = |point: &mut Point| {
        point[0] += dx;
        point[1] *= scale;
    };
    for contour in &mut glyph.contours {
        transform(&mut contour.start);
        for segment in &mut contour.segments {
            match segment {
                Segment::Line { end } => transform(end),
                Segment::Quadratic { control, end } => {
                    transform(control);
                    transform(end);
                }
                Segment::Cubic {
                    control1,
                    control2,
                    end,
                } => {
                    transform(control1);
                    transform(control2);
                    transform(end);
                }
            }
        }
    }
    glyph.advance = advance;
    Ok(())
}

/// Left bearing, advance edge, and the vertical edge farthest from the baseline.
pub fn handles([min, max]: [Point; 2], advance: f64) -> [Point; 3] {
    let middle = (min[1] + max[1]) / 2.;
    let edge = if max[1].abs() >= min[1].abs() {
        max[1]
    } else {
        min[1]
    };
    [
        [min[0], middle],
        [advance, middle],
        [(min[0] + max[0]) / 2., edge],
    ]
}
