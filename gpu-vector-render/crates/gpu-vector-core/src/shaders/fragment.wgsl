struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) klm: vec3<f32>,
    @location(1) @interpolate(flat) curve_type: u32,
}

@fragment
fn fs_main(in: VertexOutput, @builtin(front_facing) is_front: bool) -> @location(0) vec4<f32> {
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
        // Output +1 for front faces, -1 for back faces
        let val = select(-1.0, 1.0, is_front);
        return vec4<f32>(val, 0.0, 0.0, 1.0);
    } else {
        discard;
    }
    return vec4<f32>(0.0, 0.0, 0.0, 0.0);
}
