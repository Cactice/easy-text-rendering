use kurbo::CubicBez;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CubicType {
    Serpentine,
    Loop,
    Cusp,
    Quadratic,
    Line,
}

pub fn classify_cubic(cubic: &CubicBez) -> CubicType {
    let p0 = cubic.p0;
    let p1 = cubic.p1;
    let p2 = cubic.p2;
    let p3 = cubic.p3;

    // Convert to homogeneous coordinates (z=1)
    // We use a 3x3 determinant helper
    let b0 = [p0.x, p0.y, 1.0];
    let b1 = [p1.x, p1.y, 1.0];
    let b2 = [p2.x, p2.y, 1.0];
    let b3 = [p3.x, p3.y, 1.0];

    let d1 = det3x3([b3, b2, b1]);
    let d2 = -det3x3([b3, b2, b0]);
    let d3 = det3x3([b3, b1, b0]);

    let discr = d2 * d2 * (3.0 * d2 * d2 - 4.0 * d1 * d3);
    const EPSILON: f64 = 1e-6;

    if discr.abs() < EPSILON {
        if d1.abs() < EPSILON && d2.abs() < EPSILON && d3.abs() < EPSILON {
            CubicType::Line
        } else {
            CubicType::Cusp
        }
    } else if discr > 0.0 {
        CubicType::Serpentine
    } else {
        CubicType::Loop
    }
}

fn det3x3(pts: [[f64; 3]; 3]) -> f64 {
    pts[0][0] * (pts[1][1] * pts[2][2] - pts[1][2] * pts[2][1])
        - pts[0][1] * (pts[1][0] * pts[2][2] - pts[1][2] * pts[2][0])
        + pts[0][2] * (pts[1][0] * pts[2][1] - pts[1][1] * pts[2][0])
}

pub fn compute_cubic_coords(_cubic: &CubicBez, _curve_type: CubicType) -> [(f32, f32, f32); 3] {
    // This is a simplified placeholder.
    // Real implementation needs the full Loop-Blinn coordinate generation logic.
    // For now, we'll return dummy coordinates to get the structure right.
    // TODO: Implement full Loop-Blinn coordinate generation

    // In a real implementation, we'd solve for the KLM coordinates based on the classification.
    // For now, just returning something that won't crash.
    [(0.0, 0.0, 0.0), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0)]
}
