//! Native headless viewer, from CamCraft design notes and the public WebGPU/wgpu specification.
mod gpu;
mod objects;
mod overlay;
mod target;
mod volume;
mod volume_host;

use crate::{
    geometry::{self, review},
    types::{Camera, Document, Mode, Node, Overlay, Scene, View},
};
use glam::Mat4;
use std::sync::{Arc, Mutex};

pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    triangles: wgpu::RenderPipeline,
    lines: wgpu::RenderPipeline,
    meshes: Vec<objects::Object>,
    mount: Option<review::Mount>,
    grid: objects::Object,
    path: objects::Path,
    volume: Option<volume_host::Volume>,
    depth_format: wgpu::TextureFormat,
    overlay_pipelines: Option<overlay::Pipelines>,
    overlay: Option<overlay::Cache>,
    target: Option<target::Target>,
    failure: Arc<Mutex<Option<String>>>,
}
impl Renderer {
    pub fn new(doc: &Document) -> Result<Self, String> {
        if wgpu::Instance::enabled_backend_features().is_empty() {
            return Err("No WebGPU backend enabled in this build".into());
        }
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            force_fallback_adapter: false,
            compatible_surface: None,
            apply_limit_buckets: false,
        }))
        .or_else(|_| {
            pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                force_fallback_adapter: true,
                ..Default::default()
            }))
        })
        .map_err(|e| format!("No offscreen graphics adapter: {e}"))?;
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("CamCraft offscreen viewer"),
            ..Default::default()
        }))
        .map_err(|e| format!("Cannot create graphics device: {e}"))?;
        let failure = Arc::new(Mutex::new(None));
        let reported = Arc::clone(&failure);
        device.on_uncaptured_error(Arc::new(move |error: wgpu::Error| {
            eprintln!("Viewer GPU error: {error}");
            if let Ok(mut slot) = reported.lock() {
                *slot = Some(error.to_string());
            }
        }));
        let errors = gpu::Errors::new(&device);
        let depth_format = if doc.history.is_some() {
            gpu::DEPTH
        } else {
            gpu::DEPTH_STENCIL
        };
        let resources = (|| {
            let triangles = gpu::pipeline(&device, gpu::SHADER, gpu::Pipeline::Mesh, depth_format);
            let lines = gpu::pipeline(&device, gpu::SHADER, gpu::Pipeline::Line, depth_format);
            let meshes = objects::meshes(&device, &triangles, doc)?;
            let grid = objects::grid(&device, &lines, doc)?;
            let path = objects::Path::new(&device, &lines, doc)?;
            let volume = doc
                .history
                .as_ref()
                .map(|h| volume_host::Volume::new(&device, &queue, h))
                .transpose()?;
            let overlay_pipelines = doc
                .history
                .is_none()
                .then(|| overlay::Pipelines::new(&device));
            Ok::<_, String>((
                triangles,
                lines,
                meshes,
                grid,
                path,
                volume,
                overlay_pipelines,
            ))
        })();
        errors
            .finish()
            .map_err(|e| format!("Viewer initialization: {e}"))?;
        let (triangles, lines, meshes, grid, path, volume, overlay_pipelines) = resources?;
        Ok(Self {
            device,
            queue,
            triangles,
            lines,
            meshes,
            mount: review::Mount::new(doc),
            grid,
            path,
            volume,
            depth_format,
            overlay_pipelines,
            overlay: None,
            target: None,
            failure,
        })
    }

    pub fn draw(
        &mut self,
        doc: &Document,
        s: &Scene,
        overlay: Option<&Arc<Overlay>>,
    ) -> Result<(Vec<u8>, Mat4), String> {
        self.check_device()?;
        if doc.meshes.len() != self.meshes.len() || doc.history.is_some() != self.volume.is_some() {
            return Err("Document changed; recreate the renderer".into());
        }
        if let Some(h) = &doc.history {
            if overlay.is_some() {
                return Err("Слои фрезерного черновика нельзя накладывать на запись съёма.".into());
            }
            if s.frame >= h.frames.len() {
                return Err("History frame is out of range".into());
            }
        }
        let errors = gpu::Errors::new(&self.device);
        let result = self
            .prepare_overlay(doc, s.overlay_revision, overlay)
            .and_then(|()| {
                let isolated = overlay.and_then(|source| source.isolated.as_ref());
                self.draw_inner(doc, s, isolated)
            });
        if let Err(error) = errors.finish() {
            self.overlay = None;
            return Err(format!("Ошибка отрисовки: {error}"));
        }
        self.check_device()?;
        result
    }

    fn check_device(&self) -> Result<(), String> {
        let failure = self
            .failure
            .lock()
            .map_err(|_| "GPU error state unavailable")?;
        match failure.as_ref() {
            Some(message) => Err(format!("Viewer GPU failure: {message}")),
            None => Ok(()),
        }
    }

    fn prepare_overlay(
        &mut self,
        doc: &Document,
        revision: u64,
        source: Option<&Arc<Overlay>>,
    ) -> Result<(), String> {
        let Some(source) = source else {
            self.overlay = None;
            return Ok(());
        };
        if self
            .overlay
            .as_ref()
            .is_some_and(|cache| cache.matches(revision, source))
        {
            return Ok(());
        }
        self.overlay = None;
        overlay::validate(source)?;
        let content = if let Some(isolated) = &source.isolated {
            if isolated.history.is_some()
                || isolated.has_machine
                || isolated.meshes.iter().any(|mesh| mesh.node != Node::Model)
            {
                return Err("Изолированный вид допускает только геометрию модели.".into());
            }
            overlay::Content::Isolated {
                meshes: objects::meshes(&self.device, &self.triangles, isolated)
                    .map_err(|e| format!("Не удалось загрузить изолированный вид: {e}"))?,
                grid: objects::grid(&self.device, &self.lines, isolated)
                    .map_err(|e| format!("Изолированный вид: не удалось построить сетку: {e}"))?,
            }
        } else {
            let pipelines = self
                .overlay_pipelines
                .as_ref()
                .ok_or("Недоступна подсветка граней")?;
            overlay::Content::Marks(pipelines.upload(&self.device, source, doc, &self.lines)?)
        };
        self.overlay = Some(overlay::Cache::new(revision, source, content));
        Ok(())
    }

    fn draw_inner(
        &mut self,
        doc: &Document,
        scene: &Scene,
        isolated: Option<&Document>,
    ) -> Result<(Vec<u8>, Mat4), String> {
        let mut scene = *scene;
        if isolated.is_some() {
            scene.mode = Mode::Model;
            scene.section = false;
            if matches!(scene.view, View::Table | View::Machine) {
                scene.view = View::Part;
            }
        }
        let s = &scene;
        if self.target.as_ref().is_none_or(|t| t.size != s.size) {
            self.target = Some(target::Target::new(
                &self.device,
                s.size,
                self.depth_format,
            )?);
        }
        let (meshes, grid, marks) = match self.overlay.as_ref().map(|cache| &cache.content) {
            Some(overlay::Content::Isolated { meshes, grid }) => (meshes, grid, None),
            Some(overlay::Content::Marks(marks)) => (&self.meshes, &self.grid, Some(marks)),
            None => (&self.meshes, &self.grid, None),
        };
        let doc = isolated.unwrap_or(doc);
        let framing = marks
            .and_then(|marks| marks.framing.as_deref())
            .unwrap_or(doc);
        let (camera, placement) = view_transforms(doc, framing, s, self.mount.as_ref())?;
        let model = placement.model;
        for mesh in meshes {
            mesh.update(&self.queue, &camera, placement.mesh(mesh.node), s.size)?;
        }
        grid.update(&self.queue, &camera, camera.stock, s.size)?;
        if let Some(marks) = marks {
            marks.update(&self.queue, &camera, model, s)?;
        }
        if let Some(volume) = &self.volume {
            self.path
                .object
                .update(&self.queue, &camera, camera.stock, s.size)?;
            volume.update(&self.queue, &camera, s)?;
        }
        let target = self.target.as_ref().ok_or("Missing viewport attachments")?;
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Native viewer"),
            });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Native viewer"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target.color,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 46. / 255.,
                            g: 52. / 255.,
                            b: 64. / 255.,
                            a: 1.,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &target.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: self.overlay_pipelines.as_ref().map(|_| wgpu::Operations {
                        load: wgpu::LoadOp::Clear(0),
                        store: wgpu::StoreOp::Discard,
                    }),
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.triangles);
            for mesh in meshes {
                if geometry::visible(mesh.node, s)
                    && !(mesh.node == Node::Model && self.volume.is_some())
                {
                    mesh.draw(&mut pass, mesh.count);
                }
            }
            if let Some(volume) = &self.volume {
                volume.draw(&mut pass);
            }
            pass.set_pipeline(&self.lines);
            if s.view == View::Part {
                grid.draw(&mut pass, grid.count);
            }
            if doc.history.is_some() && s.path && s.mode == Mode::Preview {
                self.path.object.draw(&mut pass, self.path.count(s.frame));
            }
            if let (Some(pipelines), Some(marks)) = (&self.overlay_pipelines, marks) {
                pipelines.draw(&mut pass, marks, &self.lines);
            }
        }
        target.copy(&mut encoder);
        let submission = self
            .queue
            .submit([encoder.finish()])
            .ok_or("GPU command submission failed")?;
        Ok((target.read(&self.device, submission)?, camera.vp * model))
    }
}

fn view_transforms(
    doc: &Document,
    framing: &Document,
    s: &Scene,
    mount: Option<&review::Mount>,
) -> Result<(Camera, review::Placement), String> {
    let (placement, framing) = if let Some(table) = review::pose(doc, s) {
        let mount = mount.ok_or("Не удалось определить основание детали.")?;
        // Overlay framing describes the part, not the machine or its rotary axes.
        (mount.place(table, s.review_lift)?, doc)
    } else {
        let pose = doc
            .history
            .as_ref()
            .and_then(|h| h.frames.get(s.frame))
            .map(|f| f.pose)
            .unwrap_or([0.; 5]);
        if pose.iter().any(|v| !v.is_finite()) {
            return Err("History pose contains non-finite values".into());
        }
        let mesh_pose = if s.mode == Mode::Model { [0.; 5] } else { pose };
        (review::Placement::at_pose(mesh_pose), framing)
    };
    let camera = geometry::camera(framing, s);
    if !camera.vp.is_finite() || !camera.stock.is_finite() || !camera.eye.is_finite() {
        return Err("Camera contains non-finite values".into());
    }
    Ok((camera, placement))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_framing_does_not_shift_the_mounted_part_or_its_marks() -> Result<(), String> {
        let mut doc = crate::surfaces::demo();
        doc.has_machine = true;
        let mount = review::Mount::new(&doc);
        let mut framing = crate::surfaces::demo();
        framing.has_machine = false;
        framing.radius = 1000.;
        let mut scene = Scene {
            mode: Mode::Preview,
            review_ac: [45., -30.],
            review_lift: 12.,
            ..Scene::default()
        };
        for view in [View::Table, View::Machine] {
            scene.view = view;
            let (before, plain) = view_transforms(&doc, &doc, &scene, mount.as_ref())?;
            let (camera, placed) = view_transforms(&doc, &framing, &scene, mount.as_ref())?;
            let marks_vp = camera.vp * placed.model;
            assert_eq!(marks_vp, before.vp * plain.mesh(Node::Model));
            assert_eq!(marks_vp, camera.vp * placed.mesh(Node::Model));
            assert_eq!(camera.stock, placed.mesh(Node::C));
            assert_ne!(camera.stock, Mat4::IDENTITY);
        }
        Ok(())
    }
}
