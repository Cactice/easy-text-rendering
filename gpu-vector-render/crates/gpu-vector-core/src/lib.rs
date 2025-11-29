pub mod path;
pub mod shaders;
pub mod tessellation;

pub use glam::{Affine2, Mat3, Vec2};
pub use kurbo::{CubicBez, Point as KurboPoint, QuadBez};

// Re-export for convenience
pub type Point = Vec2;
pub type Transform = Affine2;

pub use path::{FillRule, Path, PathSegment, Shape};
pub use tessellation::{tessellate_path, TessellatedGeometry};

use bytemuck::{Pod, Zeroable};

// ============================================
// Vertex (GPU-ready with bytemuck)
// ============================================

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 2],
    pub klm: [f32; 3], // Loop-Blinn coordinates
    pub curve_type: u32,
    pub _padding: u32,
}
