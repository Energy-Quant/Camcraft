//! Mesh, grid and posted-motion buffers from CamCraft's viewer contract and machine design notes.
use super::gpu;
use crate::types::{Camera, Document, Node};
use bytemuck::{Pod, Zeroable};
use glam::Mat4;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Params {
    vp: [f32; 16],
    model: [f32; 16],
    eye: [f32; 4],
    color: [f32; 4],
    pixel: [f32; 4],
}
pub struct Object {
    pub node: Node,
    pub vertices: wgpu::Buffer,
    pub count: u32,
    pub bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    color: [f32; 3],
}
impl Object {
    pub fn new(
        device: &wgpu::Device,
        pipeline: &wgpu::RenderPipeline,
        vertices: &[[f32; 3]],
        node: Node,
        color: [f32; 3],
    ) -> Result<Self, String> {
        let count = u32::try_from(vertices.len()).map_err(|_| "Too many mesh vertices")?;
        let bytes = (vertices.len() as u64)
            .checked_mul(12)
            .ok_or("Vertex buffer overflow")?;
        if bytes > device.limits().max_buffer_size {
            return Err("Mesh exceeds GPU buffer limit".into());
        }
        if vertices.iter().flatten().any(|v| !v.is_finite())
            || color
                .iter()
                .any(|v| !v.is_finite() || !(0.0..=1.0).contains(v))
        {
            return Err("Mesh has invalid positions or colors".into());
        }
        let vertices = gpu::buffer(
            device,
            "Viewer positions",
            if count == 0 {
                &[0; 12]
            } else {
                bytemuck::cast_slice(vertices)
            },
            wgpu::BufferUsages::VERTEX,
        );
        let uniform = gpu::buffer(
            device,
            "Viewer object",
            bytemuck::bytes_of(&Params::zeroed()),
            wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        );
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Viewer object"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        Ok(Self {
            node,
            vertices,
            count,
            bind,
            uniform,
            color,
        })
    }
    pub fn update(
        &self,
        queue: &wgpu::Queue,
        camera: &Camera,
        model: Mat4,
        size: [u32; 2],
    ) -> Result<(), String> {
        if !camera.vp.is_finite() || !camera.eye.is_finite() || !model.is_finite() {
            return Err("Invalid camera or mesh transform".into());
        }
        let [r, g, b] = self.color;
        let params = Params {
            vp: camera.vp.to_cols_array(),
            model: model.to_cols_array(),
            eye: camera.eye.extend(1.).to_array(),
            color: [r, g, b, 1.],
            pixel: [
                2. / size[0].max(1) as f32,
                2. / size[1].max(1) as f32,
                0.,
                0.,
            ],
        };
        queue.write_buffer(&self.uniform, 0, bytemuck::bytes_of(&params));
        Ok(())
    }
    pub fn draw<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>, count: u32) {
        self.draw_instances(pass, count, 1);
    }
    pub fn draw_instances<'a>(
        &'a self,
        pass: &mut wgpu::RenderPass<'a>,
        count: u32,
        instances: u32,
    ) {
        if count == 0 {
            return;
        }
        pass.set_bind_group(0, &self.bind, &[]);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.draw(0..count.min(self.count), 0..instances);
    }
}

pub fn meshes(
    device: &wgpu::Device,
    pipeline: &wgpu::RenderPipeline,
    doc: &Document,
) -> Result<Vec<Object>, String> {
    doc.meshes
        .iter()
        .map(|mesh| {
            if mesh.vertices.len() % 3 != 0 {
                return Err("Mesh positions do not form triangles".into());
            }
            Object::new(device, pipeline, &mesh.vertices, mesh.node, mesh.color)
        })
        .collect()
}

pub fn grid(
    device: &wgpu::Device,
    pipeline: &wgpu::RenderPipeline,
    doc: &Document,
) -> Result<Object, String> {
    let radius = if doc.history.is_some() {
        100.
    } else {
        doc.radius
    };
    if !radius.is_finite() || radius <= 0. || !doc.center.is_finite() {
        return Err("Invalid document bounds".into());
    }
    let step = 10_f32.powf((radius / 5.).log10().floor());
    let center = if doc.history.is_some() {
        glam::Vec3::ZERO
    } else {
        doc.center
    };
    let z = if doc.history.is_some() {
        -0.1
    } else {
        center.z - radius - 0.1
    };
    let extent = step * 20.;
    let mut vertices = Vec::with_capacity(164);
    for i in -20..=20 {
        let k = i as f32 * step;
        vertices.extend_from_slice(&[
            [center.x + k, center.y - extent, z],
            [center.x + k, center.y + extent, z],
            [center.x - extent, center.y + k, z],
            [center.x + extent, center.y + k, z],
        ]);
    }
    Object::new(
        device,
        pipeline,
        &vertices,
        Node::Base,
        [0.215, 0.244, 0.290],
    )
}

pub struct Path {
    pub object: Object,
    ends: Vec<u32>,
}
impl Path {
    pub fn new(
        device: &wgpu::Device,
        pipeline: &wgpu::RenderPipeline,
        doc: &Document,
    ) -> Result<Self, String> {
        let mut vertices = Vec::new();
        let mut ends = Vec::new();
        if let Some(h) = &doc.history {
            let capacity = h.frames.len().checked_mul(2).ok_or("Path size overflow")?;
            if capacity as u64 * 12 > device.limits().max_buffer_size {
                return Err("Posted path exceeds GPU buffer limit".into());
            }
            vertices
                .try_reserve(capacity)
                .map_err(|e| format!("Path allocation: {e}"))?;
            ends.try_reserve(h.frames.len())
                .map_err(|e| format!("Path index allocation: {e}"))?;
            for (i, frame) in h.frames.iter().enumerate() {
                if i > 0
                    && h.labels
                        .get(i)
                        .is_some_and(|l| l.motion.eq_ignore_ascii_case("cut"))
                {
                    let prior = &h.frames[i - 1];
                    vertices.push([prior.pose[0], prior.pose[1], prior.pose[2]]);
                    vertices.push([frame.pose[0], frame.pose[1], frame.pose[2]]);
                }
                ends.push(u32::try_from(vertices.len()).map_err(|_| "Posted path too long")?);
            }
        }
        Ok(Self {
            object: Object::new(device, pipeline, &vertices, Node::Model, [0.35, 0.76, 0.77])?,
            ends,
        })
    }
    pub fn count(&self, frame: usize) -> u32 {
        self.ends.get(frame).copied().unwrap_or(0)
    }
}
