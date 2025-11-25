pub const VERTEX_SHADER: &str = include_str!("shaders/vertex.wgsl");
pub const FRAGMENT_SHADER: &str = include_str!("shaders/fragment.wgsl");

/// Describes shader requirements and interface
#[derive(Debug, Clone)]
pub struct ShaderInterface {
    pub vertex_entry: &'static str,
    pub fragment_entry: &'static str,
    pub vertex_attributes: &'static [VertexAttribute],
    pub bind_groups: &'static [BindGroupLayout],
}

#[derive(Debug, Clone)]
pub struct VertexAttribute {
    pub location: u32,
    pub format: VertexFormat,
    pub name: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub enum VertexFormat {
    Float32x2,
    Float32x3,
    Uint32,
}

#[derive(Debug, Clone)]
pub struct BindGroupLayout {
    pub binding: u32,
    pub binding_type: BindingType,
    pub name: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub enum BindingType {
    Uniform,
    Texture,
    Sampler,
}

/// Standard shader interface for Loop-Blinn rendering
pub const STANDARD_INTERFACE: ShaderInterface = ShaderInterface {
    vertex_entry: "vs_main",
    fragment_entry: "fs_main",
    vertex_attributes: &[
        VertexAttribute {
            location: 0,
            format: VertexFormat::Float32x2,
            name: "position",
        },
        VertexAttribute {
            location: 1,
            format: VertexFormat::Float32x3,
            name: "klm",
        },
        VertexAttribute {
            location: 2,
            format: VertexFormat::Uint32,
            name: "curve_type",
        },
    ],
    bind_groups: &[
        BindGroupLayout {
            binding: 0,
            binding_type: BindingType::Uniform,
            name: "uniforms",
        },
    ],
};
