//! Voxel texture and ray-caster uniforms from the local history contract and WebGPU specification.
use super::{gpu, volume};
use crate::types::{Camera, History, Mode, Scene};
use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Params {
    inverse_vp: [f32; 16],
    inverse_stock: [f32; 16],
    stock_vp: [f32; 16],
    eye: [f32; 4],
    low_pitch: [f32; 4],
    dims_frame: [u32; 4],
    flags: [u32; 4],
}
pub struct Volume {
    pub pipeline: wgpu::RenderPipeline,
    pub bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    dims: [u32; 3],
    low: [f32; 3],
    pitch: f32,
}
impl Volume {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, h: &History) -> Result<Self, String> {
        let max = device.limits().max_texture_dimension_3d;
        if h.dims.iter().any(|&v| v == 0 || v > max)
            || !h.pitch.is_finite()
            || h.pitch <= 0.
            || h.low.iter().any(|v| !v.is_finite())
        {
            return Err("Invalid voxel grid dimensions or bounds".into());
        }
        let count = h
            .dims
            .iter()
            .try_fold(1usize, |n, &d| n.checked_mul(d as usize))
            .ok_or("Voxel size overflow")?;
        if count != h.cells.len() {
            return Err("Voxel cell count does not match dimensions".into());
        }
        if h.dims
            .iter()
            .zip(h.low)
            .any(|(&d, l)| !(l + d as f32 * h.pitch).is_finite())
        {
            return Err("Voxel bounds overflow".into());
        }
        let [x, y, z] = h.dims;
        let size = wgpu::Extent3d {
            width: x,
            height: y,
            depth_or_array_layers: z,
        };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Material history"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D3,
            format: wgpu::TextureFormat::R32Uint,
            usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: Some(wgpu::TextureViewDimension::D3),
        });
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            bytemuck::cast_slice(&h.cells),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(x.checked_mul(4).ok_or("Voxel row overflow")?),
                rows_per_image: Some(y),
            },
            size,
        );
        let view = texture.create_view(&Default::default());
        let pipeline = gpu::pipeline(device, volume::SHADER, gpu::Pipeline::Volume, gpu::DEPTH);
        let uniform = gpu::buffer(
            device,
            "Volume parameters",
            bytemuck::bytes_of(&Params::zeroed()),
            wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        );
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Material history"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
            ],
        });
        Ok(Self {
            pipeline,
            bind,
            uniform,
            dims: h.dims,
            low: h.low,
            pitch: h.pitch,
        })
    }
    pub fn update(
        &self,
        queue: &wgpu::Queue,
        camera: &Camera,
        scene: &Scene,
    ) -> Result<(), String> {
        let inverse_vp = camera.vp.inverse();
        let inverse_stock = camera.stock.inverse();
        if !inverse_vp.is_finite() || !inverse_stock.is_finite() {
            return Err("Volume camera is singular".into());
        }
        let [x, y, z] = self.dims;
        let [lx, ly, lz] = self.low;
        let params = Params {
            inverse_vp: inverse_vp.to_cols_array(),
            inverse_stock: inverse_stock.to_cols_array(),
            stock_vp: (camera.vp * camera.stock).to_cols_array(),
            eye: camera.eye.extend(1.).to_array(),
            low_pitch: [lx, ly, lz, self.pitch],
            dims_frame: [
                x,
                y,
                z,
                u32::try_from(scene.frame).map_err(|_| "History frame overflow")?,
            ],
            flags: [
                u32::from(scene.mode == Mode::Model),
                u32::from(scene.allowance),
                u32::from(scene.section),
                scene.size[0] | (scene.size[1] << 16),
            ],
        };
        queue.write_buffer(&self.uniform, 0, bytemuck::bytes_of(&params));
        Ok(())
    }
    pub fn draw<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>) {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind, &[]);
        pass.draw(0..3, 0..1);
    }
}
