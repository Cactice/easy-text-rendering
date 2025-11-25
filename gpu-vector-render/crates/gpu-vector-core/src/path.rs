use smallvec::SmallVec;
use glam::{Vec2, Affine2};
use kurbo::{CubicBez, QuadBez, Rect, Shape as KurboShape};

pub type Point = Vec2;
pub type Transform = Affine2;

#[derive(Debug, Clone)]
pub enum PathSegment {
    MoveTo(Point),
    LineTo(Point),
    QuadTo(QuadBez),
    CubicTo(CubicBez),
    Close,
}

#[derive(Debug, Clone)]
pub struct Path {
    pub segments: SmallVec<[PathSegment; 16]>,
    pub transform: Transform,
}

impl Path {
    pub fn new() -> Self {
        Self {
            segments: SmallVec::new(),
            transform: Transform::IDENTITY,
        }
    }

    pub fn flatten(&self, tolerance: f64) -> Self {
        let mut flattened = Path {
            segments: SmallVec::new(),
            transform: self.transform,
        };

        for segment in &self.segments {
            match segment {
                PathSegment::CubicTo(cubic) => {
                    for el in cubic.path_elements(tolerance) {
                        if let kurbo::PathEl::LineTo(p) = el {
                            flattened.segments.push(
                                PathSegment::LineTo(Vec2::new(p.x as f32, p.y as f32))
                            );
                        }
                    }
                }
                PathSegment::QuadTo(quad) => {
                    for el in quad.path_elements(tolerance) {
                        if let kurbo::PathEl::LineTo(p) = el {
                            flattened.segments.push(
                                PathSegment::LineTo(Vec2::new(p.x as f32, p.y as f32))
                            );
                        }
                    }
                }
                other => flattened.segments.push(other.clone()),
            }
        }
        flattened
    }

    pub fn bounding_box(&self) -> Option<Rect> {
        let mut bbox: Option<Rect> = None;

        for segment in &self.segments {
            let seg_bbox = match segment {
                PathSegment::CubicTo(c) => c.bounding_box(),
                PathSegment::QuadTo(q) => q.bounding_box(),
                PathSegment::LineTo(p) => {
                    Rect::from_points(
                        (p.x as f64, p.y as f64),
                        (p.x as f64, p.y as f64)
                    )
                }
                _ => continue,
            };

            bbox = Some(match bbox {
                None => seg_bbox,
                Some(b) => b.union(seg_bbox),
            });
        }
        bbox
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FillRule {
    NonZero,
    EvenOdd,
}

#[derive(Debug, Clone)]
pub struct Shape {
    pub path: Path,
    pub fill_rule: FillRule,
}
