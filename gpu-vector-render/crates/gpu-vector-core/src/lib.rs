pub mod path;
pub mod tessellation;
pub mod shaders;

pub use glam::{Vec2, Mat3, Affine2};
pub use kurbo::{Point as KurboPoint, CubicBez, QuadBez};

// Re-export for convenience
pub type Point = Vec2;
pub type Transform = Affine2;

pub use path::{Path, PathSegment, Shape, FillRule};
pub use tessellation::{Tessellator, TessellatedGeometry};

use bytemuck::{Pod, Zeroable};

// ============================================
// Vertex (GPU-ready with bytemuck)
// ============================================

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 2],
    pub klm: [f32; 3],        // Loop-Blinn coordinates
    pub curve_type: u32,
    pub _padding: u32,
}
