use glam::{Affine2, Mat3};
use gpu_vector_core::{FillRule, Path, PathSegment, Point, Shape, Transform};
use smallvec::SmallVec;
use usvg::{self, Node};

pub struct UsvgConverter {
    pub flatten_groups: bool,
}

impl UsvgConverter {
    pub fn new() -> Self {
        Self {
            flatten_groups: true,
        }
    }

    pub fn convert_tree(&self, tree: &usvg::Tree) -> Vec<Shape> {
        let mut shapes = Vec::new();
        self.convert_group(&tree.root(), Transform::IDENTITY, &mut shapes);
        shapes
    }

    fn convert_group(
        &self,
        group: &usvg::Group,
        parent_transform: Transform,
        shapes: &mut Vec<Shape>,
    ) {
        for node in group.children() {
            match node {
                Node::Group(g) => {
                    println!("Node: Group");
                    let transform = self.convert_transform(g.transform());
                    let combined_transform = parent_transform * transform;
                    self.convert_group(g, combined_transform, shapes);
                }
                Node::Path(p) => {
                    println!("Node: Path");
                    if let Some(shape) = self.convert_path(p, parent_transform) {
                        shapes.push(shape);
                    }
                }
                Node::Image(_) => println!("Node: Image (ignored)"),
                Node::Text(a) => {
                    let g = a.flattened();
                    let transform = self.convert_transform(g.transform());
                    let combined_transform = parent_transform * transform;
                    self.convert_group(g, combined_transform, shapes);
                }
            }
        }
    }

    fn convert_path(&self, path: &usvg::Path, _parent_transform: Transform) -> Option<Shape> {
        // if path.visibility != usvg::Visibility::Visible {
        //     return None;
        // }

        // Only handle fills for now
        if path.fill().is_none() {
            return None;
        }

        // Use absolute transform directly
        let combined_transform = self.convert_transform(path.abs_transform());

        let mut segments = SmallVec::new();

        // Iterate over path segments
        for segment in path.data().segments() {
            match segment {
                usvg::tiny_skia_path::PathSegment::MoveTo(p) => {
                    segments.push(PathSegment::MoveTo(Point::new(p.x, p.y)));
                }
                usvg::tiny_skia_path::PathSegment::LineTo(p) => {
                    segments.push(PathSegment::LineTo(Point::new(p.x, p.y)));
                }
                usvg::tiny_skia_path::PathSegment::QuadTo(p1, p2) => {
                    segments.push(PathSegment::QuadTo(gpu_vector_core::QuadBez::new(
                        gpu_vector_core::KurboPoint::new(
                            segments
                                .last()
                                .map(|s| self.end_point(s))
                                .unwrap_or(Point::ZERO)
                                .x as f64,
                            segments
                                .last()
                                .map(|s| self.end_point(s))
                                .unwrap_or(Point::ZERO)
                                .y as f64,
                        ),
                        gpu_vector_core::KurboPoint::new(p1.x as f64, p1.y as f64),
                        gpu_vector_core::KurboPoint::new(p2.x as f64, p2.y as f64),
                    )));
                }
                usvg::tiny_skia_path::PathSegment::CubicTo(p1, p2, p3) => {
                    segments.push(PathSegment::CubicTo(gpu_vector_core::CubicBez::new(
                        gpu_vector_core::KurboPoint::new(
                            segments
                                .last()
                                .map(|s| self.end_point(s))
                                .unwrap_or(Point::ZERO)
                                .x as f64,
                            segments
                                .last()
                                .map(|s| self.end_point(s))
                                .unwrap_or(Point::ZERO)
                                .y as f64,
                        ),
                        gpu_vector_core::KurboPoint::new(p1.x as f64, p1.y as f64),
                        gpu_vector_core::KurboPoint::new(p2.x as f64, p2.y as f64),
                        gpu_vector_core::KurboPoint::new(p3.x as f64, p3.y as f64),
                    )));
                }
                usvg::tiny_skia_path::PathSegment::Close => {
                    segments.push(PathSegment::Close);
                }
            }
        }

        let core_path = Path {
            segments,
            transform: combined_transform,
        };

        let fill_rule = match path
            .fill()
            .map(|f| f.rule())
            .unwrap_or(usvg::FillRule::NonZero)
        {
            usvg::FillRule::NonZero => FillRule::NonZero,
            usvg::FillRule::EvenOdd => FillRule::EvenOdd,
        };

        Some(Shape {
            path: core_path,
            fill_rule,
        })
    }

    fn convert_transform(&self, t: usvg::Transform) -> Transform {
        Affine2::from_mat3(Mat3::from_cols_array(&[
            t.sx, t.ky, 0.0, t.kx, t.sy, 0.0, t.tx, t.ty, 1.0,
        ]))
    }

    fn end_point(&self, segment: &PathSegment) -> Point {
        match segment {
            PathSegment::MoveTo(p) => *p,
            PathSegment::LineTo(p) => *p,
            PathSegment::QuadTo(q) => Point::new(q.p2.x as f32, q.p2.y as f32),
            PathSegment::CubicTo(c) => Point::new(c.p3.x as f32, c.p3.y as f32),
            PathSegment::Close => Point::ZERO, // Should track start point of subpath
        }
    }
}
