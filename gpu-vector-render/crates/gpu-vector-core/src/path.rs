use glam::{Affine2, Vec2};
use kurbo::{CubicBez, QuadBez};
use smallvec::SmallVec;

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
