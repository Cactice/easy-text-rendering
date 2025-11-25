use gpu_vector_core::Tessellator;
use gpu_vector_usvg::UsvgConverter;
use gpu_vector_wgpu::{Uniforms, VectorRenderPipeline};
use std::sync::Arc;
use winit::{
    event::*,
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};

fn main() {
    env_logger::init();
    let event_loop = EventLoop::new().unwrap();
    let window = Arc::new(WindowBuilder::new().build(&event_loop).unwrap());

    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::default());
    let surface = instance.create_surface(window.clone()).unwrap();
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::default(),
        compatible_surface: Some(&surface),
        force_fallback_adapter: false,
    }))
    .unwrap();

    let (device, queue) = pollster::block_on(adapter.request_device(
        &wgpu::DeviceDescriptor {
            label: None,
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::default(),
            memory_hints: wgpu::MemoryHints::default(),
        },
        None,
    ))
    .unwrap();

    let surface_caps = surface.get_capabilities(&adapter);
    let surface_format = surface_caps
        .formats
        .iter()
        .copied()
        .find(|f| f.is_srgb())
        .unwrap_or(surface_caps.formats[0]);

    let config = wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format: surface_format,
        width: window.inner_size().width,
        height: window.inner_size().height,
        present_mode: surface_caps.present_modes[0],
        alpha_mode: surface_caps.alpha_modes[0],
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
    };
    surface.configure(&device, &config);

    // Load system fonts
    let mut fontdb = usvg::fontdb::Database::new();
    fontdb.load_system_fonts();
    // Set generic font families
    fontdb.set_sans_serif_family("Arial Unicode MS");

    // Load SVG
    let svg_data = r#"
        <svg viewBox="0 0 100 100" xmlns="http://www.w3.org/2000/svg">
            <text x="50" y="55" font-family="Arial Unicode MS" font-size="20" fill="white" text-anchor="middle">Hello</text>
        </svg>
    "#;
    let options = usvg::Options::default();
    let tree = usvg::Tree::from_str(svg_data, &options, &fontdb).unwrap();
    let converter = UsvgConverter::new();
    let shapes = converter.convert_tree(&tree);
    println!("Converted {} shapes", shapes.len());
    for (i, shape) in shapes.iter().enumerate() {
        println!("Shape {}: {} segments", i, shape.path.segments.len());
        for segment in &shape.path.segments {
            println!("  {:?}", segment);
        }
    }

    let tessellator = Tessellator::new();
    let geometries: Vec<_> = shapes
        .iter()
        .map(|s| tessellator.tessellate(&s.path))
        .collect();

    let pipeline = VectorRenderPipeline::new(&device, surface_format);
    let gpu_geometries: Vec<_> = geometries
        .iter()
        .map(|g| pipeline.upload_geometry(&device, g))
        .collect();

    event_loop
        .run(move |event, elwt| {
            match event {
                Event::WindowEvent {
                    event: WindowEvent::CloseRequested,
                    window_id,
                } if window_id == window.id() => elwt.exit(),
                Event::WindowEvent {
                    event: WindowEvent::RedrawRequested,
                    window_id,
                } if window_id == window.id() => {
                    let output = surface.get_current_texture().unwrap();
                    let view = output
                        .texture
                        .create_view(&wgpu::TextureViewDescriptor::default());

                    // Render each shape
                    // Note: In a real app we'd clear once and accumulate.
                    // Here we just render them sequentially.
                    // Also, we need to clear the screen first.
                    // But VectorRenderPipeline::render does a LoadOp::Load.
                    // So we need a manual clear pass.

                    let mut encoder = device
                        .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
                    {
                        let _rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                            label: Some("Clear Pass"),
                            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                                view: &view,
                                resolve_target: None,
                                ops: wgpu::Operations {
                                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                                    store: wgpu::StoreOp::Store,
                                },
                            })],
                            depth_stencil_attachment: None,
                            timestamp_writes: None,
                            occlusion_query_set: None,
                        });
                    }
                    queue.submit(std::iter::once(encoder.finish()));

                    for (i, buffers) in gpu_geometries.iter().enumerate() {
                        let uniforms = Uniforms {
                            transform: [
                                [0.02, 0.0, 0.0, 0.0],
                                [0.0, -0.02, 0.0, 0.0],
                                [0.0, 0.0, 1.0, 0.0],
                                [-1.0, 1.0, 0.0, 1.0],
                            ],
                            color: [1.0, 1.0, 1.0, 1.0], // White
                        };
                        pipeline.render(
                            &device,
                            &queue,
                            &view,
                            config.width,
                            config.height,
                            buffers,
                            uniforms,
                        );
                    }

                    output.present();
                }
                _ => {}
            }
        })
        .unwrap();
}
