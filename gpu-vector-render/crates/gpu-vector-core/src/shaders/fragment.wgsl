struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) klm: vec3<f32>,
    @location(1) @interpolate(flat) curve_type: u32,
}

struct Uniforms {
    transform: mat4x4<f32>,
    color: vec4<f32>,
}

@group(0) @binding(0)
var<uniform> uniforms: Uniforms;

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    var inside = false;

    let k = in.klm.x;
    let l = in.klm.y;
    let m = in.klm.z;

    switch in.curve_type {
        case 0u: { // Line segment / Fill - always inside
            inside = true;
        }
        case 1u: { // Quadratic curve
            // Quadratic curve: x^2 - y < 0
            // k = x, l = y
            if (k * k - l < 0.0) {
                inside = true;
            }
        }
        case 2u: { // Cubic serpentine/loop/cusp (Loop-Blinn)
            // k^3 - l*m*k < 0
            let val = k * k * k - l * m * k;
            if (val < 0.0) {
                inside = true;
            }
        }
        default: {
            inside = false;
        }
    }

    if (inside) {
        // Accumulate winding number (additive blending)
        // For debug visibility, return the full color
        return uniforms.color;
    } else {
        discard;
    }
    return vec4<f32>(0.0, 0.0, 0.0, 0.0);
}
