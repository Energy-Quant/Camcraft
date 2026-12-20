//! Offscreen WebGPU pipelines, following the public wgpu 31 API and WGSL specification.
use wgpu::util::DeviceExt;

pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Bgra8Unorm;
pub const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
pub const DEPTH_STENCIL: wgpu::TextureFormat = wgpu::TextureFormat::Depth24PlusStencil8;

#[derive(Clone, Copy)]
pub enum Pipeline {
    Mesh,
    Line,
    Volume,
    OverlayFill,
    OverlayLine,
}

pub fn buffer(
    device: &wgpu::Device,
    label: &str,
    data: &[u8],
    usage: wgpu::BufferUsages,
) -> wgpu::Buffer {
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some(label),
        contents: data,
        usage,
    })
}

pub fn pipeline(
    device: &wgpu::Device,
    shader: &str,
    kind: Pipeline,
    depth_format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    let lines = matches!(kind, Pipeline::Line | Pipeline::OverlayLine);
    let volume = matches!(kind, Pipeline::Volume);
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("Native viewer shader"),
        source: wgpu::ShaderSource::Wgsl(shader.into()),
    });
    let attributes = wgpu::vertex_attr_array![0 => Float32x3];
    let buffers = [Some(wgpu::VertexBufferLayout {
        array_stride: 12,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &attributes,
    })];
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("Native viewer pipeline"),
        layout: None,
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some(if matches!(kind, Pipeline::OverlayLine) {
                "overlay_line_vertex"
            } else {
                "vertex"
            }),
            compilation_options: Default::default(),
            buffers: if volume { &[] } else { &buffers },
        },
        primitive: wgpu::PrimitiveState {
            topology: if lines {
                wgpu::PrimitiveTopology::LineList
            } else {
                wgpu::PrimitiveTopology::TriangleList
            },
            cull_mode: None,
            ..Default::default()
        },
        depth_stencil: Some(depth_state(kind, depth_format)),
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some(match kind {
                Pipeline::Line | Pipeline::OverlayLine => "line_fragment",
                Pipeline::OverlayFill => "overlay_fragment",
                Pipeline::Mesh | Pipeline::Volume => "fragment",
            }),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: FORMAT,
                blend: matches!(kind, Pipeline::OverlayFill)
                    .then_some(wgpu::BlendState::ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

fn depth_state(kind: Pipeline, format: wgpu::TextureFormat) -> wgpu::DepthStencilState {
    use wgpu::{CompareFunction, StencilFaceState, StencilOperation, StencilState};

    let mut state = wgpu::DepthStencilState {
        format,
        depth_write_enabled: Some(matches!(kind, Pipeline::Mesh | Pipeline::Volume)),
        depth_compare: Some(CompareFunction::LessEqual),
        stencil: StencilState::default(),
        bias: Default::default(),
    };
    match kind {
        Pipeline::OverlayFill => {
            let face = StencilFaceState {
                pass_op: StencilOperation::Replace,
                ..StencilFaceState::IGNORE
            };
            state.depth_compare = Some(CompareFunction::Equal);
            state.stencil = StencilState {
                front: face,
                back: face,
                read_mask: 1,
                write_mask: 1,
            };
        }
        Pipeline::OverlayLine => {
            let face = StencilFaceState {
                compare: CompareFunction::Equal,
                ..StencilFaceState::IGNORE
            };
            state.depth_compare = Some(CompareFunction::Always);
            state.stencil = StencilState {
                front: face,
                back: face,
                read_mask: 1,
                write_mask: 0,
            };
        }
        _ => {}
    }
    state
}

pub struct Errors(Vec<wgpu::ErrorScopeGuard>);
impl Errors {
    pub fn new(device: &wgpu::Device) -> Self {
        Self(
            [
                wgpu::ErrorFilter::OutOfMemory,
                wgpu::ErrorFilter::Internal,
                wgpu::ErrorFilter::Validation,
            ]
            .into_iter()
            .map(|f| device.push_error_scope(f))
            .collect(),
        )
    }
    pub fn finish(mut self) -> Result<(), String> {
        let mut errors = Vec::new();
        while let Some(scope) = self.0.pop() {
            if let Some(error) = pollster::block_on(scope.pop()) {
                errors.push(error.to_string());
            }
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors.join("; "))
        }
    }
}

pub const SHADER: &str = r#"
struct Params {
    vp: mat4x4<f32>, model: mat4x4<f32>, eye: vec4<f32>, color: vec4<f32>,
    pixel: vec4<f32>,
};
@group(0) @binding(0) var<uniform> p: Params;
struct Out { @builtin(position) @invariant clip: vec4<f32>, @location(0) world: vec3<f32> };
fn project(position: vec3<f32>) -> Out {
    let world = p.model * vec4(position, 1.0);
    var out: Out; out.clip = p.vp * world; out.world = world.xyz; return out;
}
@vertex fn vertex(@location(0) position: vec3<f32>) -> Out {
    return project(position);
}
@vertex fn overlay_line_vertex(
    @location(0) position: vec3<f32>, @builtin(instance_index) instance: u32,
) -> Out {
    // Cover both sides of the line's sample before stencil clips to the visible face.
    let offsets = array(vec2(0., 0.), vec2(1., 0.), vec2(-1., 0.), vec2(0., 1.), vec2(0., -1.));
    var out = project(position);
    out.clip = vec4(out.clip.xy + offsets[instance] * p.pixel.xy * out.clip.w, out.clip.zw);
    return out;
}
@fragment fn line_fragment() -> @location(0) vec4<f32> { return vec4(p.color.xyz, 1.0); }
@fragment fn overlay_fragment() -> @location(0) vec4<f32> { return vec4(p.color.xyz, 0.31); }
@fragment fn fragment(@location(0) world: vec3<f32>) -> @location(0) vec4<f32> {
    let cross_normal = cross(dpdx(world), dpdy(world));
    let length2 = dot(cross_normal, cross_normal);
    if (length2 < 1e-20) { discard; }
    var n = cross_normal * inverseSqrt(length2);
    let v = normalize(p.eye.xyz - world);
    if (dot(n,v) < 0.0) { n = -n; }
    let l = normalize(vec3(0.35,-0.5,0.8));
    let diffuse = max(dot(n,l),0.0);
    let half_sum = l+v;
    let half_vector = half_sum * inverseSqrt(max(dot(half_sum,half_sum),1e-8));
    let specular = pow(max(dot(n,half_vector),0.0),48.0);
    let rim = pow(max(1.0-max(dot(n,v),0.0),0.0),3.0);
    // Input colors and the unorm output are in display space.
    let color = p.color.xyz * (0.32 + diffuse*0.65) + vec3(0.24)*specular + vec3(0.08)*rim;
    return vec4(clamp(color,vec3(0.0),vec3(1.0)),1.0);
}
"#;
