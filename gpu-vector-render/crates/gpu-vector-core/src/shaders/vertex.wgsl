struct VertexInput {
    @location(0) position: vec2<f32>,
    @location(1) klm: vec3<f32>,
    @location(2) curve_type: u32,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) klm: vec3<f32>,
    @location(1) @interpolate(flat) curve_type: u32,
}

struct Uniforms {
    transform: mat4x4<f32>,
    color: vec4<f32>,
}

@group(0) @binding(0)
var<uniform> uniforms: Uniforms;

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    out.clip_position = uniforms.transform * vec4<f32>(in.position, 0.0, 1.0);
    out.klm = in.klm;
    out.curve_type = in.curve_type;
    return out;
}
