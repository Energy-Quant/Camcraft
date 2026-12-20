//! Cached offscreen attachments and aligned CPU readback from the public WebGPU copy rules.
use super::gpu;
use std::time::Duration;

pub struct Target {
    pub size: [u32; 2],
    texture: wgpu::Texture,
    pub color: wgpu::TextureView,
    pub depth: wgpu::TextureView,
    readback: wgpu::Buffer,
    pitch: u32,
}
impl Target {
    pub fn new(
        device: &wgpu::Device,
        size: [u32; 2],
        depth_format: wgpu::TextureFormat,
    ) -> Result<Self, String> {
        let [w, h] = size;
        let max = device.limits().max_texture_dimension_2d.min(65535);
        if w == 0 || h == 0 || w > max || h > max {
            return Err("Invalid viewport dimensions".into());
        }
        let row = w.checked_mul(4).ok_or("Viewport row overflow")?;
        let pitch = row.checked_add(255).ok_or("Viewport pitch overflow")? / 256 * 256;
        let bytes = u64::from(pitch)
            .checked_mul(u64::from(h))
            .ok_or("Viewport allocation overflow")?;
        if bytes > device.limits().max_buffer_size || bytes > 512 * 1024 * 1024 {
            return Err("Viewport exceeds readback memory limit".into());
        }
        let descriptor = wgpu::TextureDescriptor {
            label: Some("Native viewport"),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: gpu::FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        };
        let texture = device.create_texture(&descriptor);
        let color = texture.create_view(&Default::default());
        let depth = device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("Native viewport depth"),
                format: depth_format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                ..descriptor
            })
            .create_view(&Default::default());
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Native viewport readback"),
            size: bytes,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        Ok(Self {
            size,
            texture,
            color,
            depth,
            readback,
            pitch,
        })
    }
    pub fn copy(&self, encoder: &mut wgpu::CommandEncoder) {
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &self.readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(self.pitch),
                    rows_per_image: Some(self.size[1]),
                },
            },
            wgpu::Extent3d {
                width: self.size[0],
                height: self.size[1],
                depth_or_array_layers: 1,
            },
        );
    }
    pub fn read(
        &self,
        device: &wgpu::Device,
        submission: wgpu::SubmissionIndex,
    ) -> Result<Vec<u8>, String> {
        let (tx, rx) = std::sync::mpsc::sync_channel(1);
        self.readback
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |r| {
                let _ = tx.send(r);
            });
        let result = (|| {
            device
                .poll(wgpu::PollType::Wait {
                    submission_index: Some(submission),
                    timeout: Some(Duration::from_secs(30)),
                })
                .map_err(|e| format!("GPU readback: {e}"))?;
            rx.recv_timeout(Duration::from_secs(1))
                .map_err(|e| format!("GPU mapping callback: {e}"))?
                .map_err(|e| format!("GPU mapping: {e}"))?;
            let mapped = self
                .readback
                .slice(..)
                .get_mapped_range()
                .map_err(|e| format!("GPU mapped range: {e}"))?;
            let row = self.size[0] as usize * 4;
            let length = row
                .checked_mul(self.size[1] as usize)
                .ok_or("Image size overflow")?;
            let mut out = Vec::new();
            out.try_reserve_exact(length)
                .map_err(|e| format!("Image allocation: {e}"))?;
            for source in mapped.chunks_exact(self.pitch as usize) {
                out.extend_from_slice(&source[..row]);
            }
            Ok(out)
        })();
        self.readback.unmap();
        result
    }
}
