@group(0) @binding(0) var accum_texture: texture_2d<f32>;
struct Uniforms {
    transform: mat4x4<f32>,
    color: vec4<f32>,
}
@group(0) @binding(1) var<uniform> uniforms: Uniforms;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
}

@vertex
fn vs_main(@builtin(vertex_index) vertex_index: u32) -> VertexOutput {
    var out: VertexOutput;
    let uv = vec2<f32>(f32((vertex_index << 1u) & 2u), f32(vertex_index & 2u));
    out.position = vec4<f32>(uv * 2.0 - 1.0, 0.0, 1.0);
    // WGPU coordinate system: Y up. UV: Y down?
    // We just need to cover the screen.
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let winding = textureLoad(accum_texture, vec2<i32>(in.position.xy), 0).r;
    if (abs(winding) > 0.01) {
        return uniforms.color;
    }
    discard;
}
