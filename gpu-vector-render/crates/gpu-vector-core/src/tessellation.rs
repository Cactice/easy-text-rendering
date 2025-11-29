use crate::{FillRule, Path, PathSegment, Point, Vertex};

#[derive(Debug, Clone)]
pub struct TessellatedGeometry {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub fill_rule: FillRule,
}

pub fn tessellate_path(path: &Path) -> TessellatedGeometry {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    let mut anchor = if let Some(PathSegment::MoveTo(p)) = path.segments.first() {
        *p
    } else {
        Point::new(0.0, 0.0)
    };

    let mut current_pos = anchor;

    for segment in &path.segments {
        match segment {
            PathSegment::MoveTo(p) => {
                current_pos = *p;
                anchor = *p;
            }
            PathSegment::LineTo(p) => {
                add_triangle(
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

                add_triangle(
                    &mut vertices,
                    &mut indices,
                    anchor,
                    p0,
                    p2,
                    0,
                    [(0.0, 0.0, 0.0); 3],
                );

                let klm = [(0.0, 0.0, 0.0), (0.5, 0.0, 0.0), (1.0, 1.0, 0.0)];
                add_triangle(&mut vertices, &mut indices, p0, p1, p2, 1, klm);
                current_pos = p2;
            }
            PathSegment::CubicTo(cubic) => {
                for (_, _, quad) in cubic.to_quads(0.1) {
                    let p0 = Point::new(quad.p0.x as f32, quad.p0.y as f32);
                    let p1 = Point::new(quad.p1.x as f32, quad.p1.y as f32);
                    let p2 = Point::new(quad.p2.x as f32, quad.p2.y as f32);

                    add_triangle(
                        &mut vertices,
                        &mut indices,
                        anchor,
                        p0,
                        p2,
                        0,
                        [(0.0, 0.0, 0.0); 3],
                    );

                    let klm = [(0.0, 0.0, 0.0), (0.5, 0.0, 0.0), (1.0, 1.0, 0.0)];
                    add_triangle(&mut vertices, &mut indices, p0, p1, p2, 1, klm);
                    current_pos = p2;
                }
            }
            PathSegment::Close => {}
        }
    }

    TessellatedGeometry {
        vertices,
        indices,
        fill_rule: FillRule::NonZero,
    }
}

fn add_triangle(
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
    indices.extend_from_slice(&[base_idx, base_idx + 1, base_idx + 2]);
}
