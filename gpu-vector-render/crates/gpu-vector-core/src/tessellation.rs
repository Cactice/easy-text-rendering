pub mod cubic;

use crate::{FillRule, Path, PathSegment, Point, Vertex};

#[derive(Debug, Clone)]
pub struct TessellatedGeometry {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub fill_rule: FillRule,
}

pub struct Tessellator {
    // Config options could go here
}

impl Tessellator {
    pub fn new() -> Self {
        Self {}
    }

    pub fn tessellate(&self, path: &Path) -> TessellatedGeometry {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();

        // Simple anchor strategy: use the first point of the path or (0,0)
        let mut anchor = if let Some(PathSegment::MoveTo(p)) = path.segments.first() {
            *p
        } else {
            Point::new(0.0, 0.0)
        };

        // We need to track the current position
        let mut current_pos = anchor;

        for segment in &path.segments {
            match segment {
                PathSegment::MoveTo(p) => {
                    current_pos = *p;
                    anchor = *p;
                }
                PathSegment::LineTo(p) => {
                    // Triangle fan for the fill
                    self.add_triangle(
                        &mut vertices,
                        &mut indices,
                        anchor,
                        current_pos,
                        *p,
                        0,
                        [(0.0, 0.0, 0.0); 3],
                    );
                    current_pos = *p;
                }
                PathSegment::QuadTo(quad) => {
                    let p0 = Point::new(quad.p0.x as f32, quad.p0.y as f32);
                    let p1 = Point::new(quad.p1.x as f32, quad.p1.y as f32);
                    let p2 = Point::new(quad.p2.x as f32, quad.p2.y as f32);

                    // 1. Triangle fan for the fill
                    self.add_triangle(
                        &mut vertices,
                        &mut indices,
                        anchor,
                        p0,
                        p2,
                        0,
                        [(0.0, 0.0, 0.0); 3],
                    );

                    // 2. Quadratic curve triangle
                    // KLM for x^2 - y < 0
                    // P0(0,0), P1(0.5, 0), P2(1,1)
                    let klm = [
                        (0.0, 0.0, 0.0), // P0
                        (0.5, 0.0, 0.0), // P1
                        (1.0, 1.0, 0.0), // P2
                    ];

                    self.add_triangle(&mut vertices, &mut indices, p0, p1, p2, 1, klm);
                    current_pos = p2;
                }
                PathSegment::CubicTo(cubic) => {
                    // Approximate cubic with quadratics
                    for (_, _, quad) in cubic.to_quads(0.1) {
                        let p0 = Point::new(quad.p0.x as f32, quad.p0.y as f32);
                        let p1 = Point::new(quad.p1.x as f32, quad.p1.y as f32);
                        let p2 = Point::new(quad.p2.x as f32, quad.p2.y as f32);

                        // 1. Triangle fan for the fill
                        self.add_triangle(
                            &mut vertices,
                            &mut indices,
                            anchor,
                            p0,
                            p2,
                            0,
                            [(0.0, 0.0, 0.0); 3],
                        );

                        // 2. Quadratic curve triangle
                        let klm = [
                            (0.0, 0.0, 0.0), // P0
                            (0.5, 0.0, 0.0), // P1
                            (1.0, 1.0, 0.0), // P2
                        ];

                        self.add_triangle(&mut vertices, &mut indices, p0, p1, p2, 1, klm);
                        current_pos = p2;
                    }
                }
                PathSegment::Close => {
                    // Close the path: connect current to anchor?
                    // The fan already connects everything to anchor.
                    // We just need to ensure the last point connects to the first point of the subpath.
                    // If we just used a fan from anchor, and the path is closed,
                    // the fan covers the interior.
                    // If the path is not closed, we might have a gap?
                    // SVG paths are usually filled by connecting end to start implicitly.
                }
            }
        }

        TessellatedGeometry {
            vertices,
            indices,
            fill_rule: FillRule::NonZero,
        }
    }

    fn add_triangle(
        &self,
        vertices: &mut Vec<Vertex>,
        indices: &mut Vec<u32>,
        p0: Point,
        p1: Point,
        p2: Point,
        curve_type: u32,
        klm: [(f32, f32, f32); 3],
    ) {
        let base_idx = vertices.len() as u32;

        vertices.push(Vertex {
            position: [p0.x, p0.y],
            klm: [klm[0].0, klm[0].1, klm[0].2],
            curve_type,
            _padding: 0,
        });
        vertices.push(Vertex {
            position: [p1.x, p1.y],
            klm: [klm[1].0, klm[1].1, klm[1].2],
            curve_type,
            _padding: 0,
        });
        vertices.push(Vertex {
            position: [p2.x, p2.y],
            klm: [klm[2].0, klm[2].1, klm[2].2],
            curve_type,
            _padding: 0,
        });

        indices.push(base_idx);
        indices.push(base_idx + 1);
        indices.push(base_idx + 2);
    }
}
