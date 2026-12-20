//! Static authoring overlays using WebGPU depth and stencil tests.
use super::{gpu, objects};
use crate::types::{Camera, Document, Node, Overlay, Scene};
use glam::{Mat4, Vec3};
use std::sync::{Arc, Weak};

pub(super) fn validate(source: &Overlay) -> Result<(), String> {
    let lines = [
        &source.edges,
        &source.cuts,
        &source.links,
        &source.approaches,
        &source.fixture,
        &source.construction,
    ];
    if source.fill.len() % 3 != 0 || lines.iter().any(|v| v.len() % 2 != 0) {
        return Err("Неполные треугольники или отрезки в слое построений.".into());
    }
    if source.isolated.is_some() && (!source.fill.is_empty() || lines.iter().any(|v| !v.is_empty()))
    {
        return Err("Вид сборки инструмента нельзя смешивать со слоями детали.".into());
    }
    if source.fill.is_empty() && (!source.edges.is_empty() || !source.construction.is_empty()) {
        return Err("Для линий построения нужна выбранная грань.".into());
    }
    let linked = !source.links.is_empty() && !source.approaches.is_empty();
    let has_moves = !source.links.is_empty() || !source.approaches.is_empty();
    if (has_moves && (!linked || source.cuts.is_empty()))
        || (source.checked_fixture && (source.fixture.is_empty() || !linked))
    {
        return Err(
            "Переходы, врезания и отметка проверки должны соответствовать проходам.".into(),
        );
    }
    if !source.cuts.is_empty()
        && (source.fill.is_empty() || (!source.fixture.is_empty() && !source.checked_fixture))
    {
        return Err(
            "Нельзя показывать проходы без выбранной грани или с непроверенной оснасткой.".into(),
        );
    }
    Ok(())
}

// The static camera uses only the centre and bounding radius. Expand its frame on
// upload, not on every draw; the original model and the picking geometry stay intact.
fn framing(doc: &Document, source: &Overlay) -> Result<Option<Box<Document>>, String> {
    let mut radius = doc.radius;
    for &p in source
        .fixture
        .iter()
        .chain(&source.construction)
        .chain(&source.links)
        .chain(&source.approaches)
    {
        let distance = Vec3::from_array(p).distance(doc.center);
        if !distance.is_finite() || distance > 1_000_000. {
            return Err("Построения выходят за допустимые габариты сцены.".into());
        }
        radius = radius.max(distance);
    }
    Ok((radius > doc.radius).then(|| {
        Box::new(Document {
            name: String::new(),
            history: None,
            meshes: Vec::new(),
            center: doc.center,
            radius,
            has_machine: false,
            notes: Vec::new(),
        })
    }))
}

pub struct Pipelines {
    fill: wgpu::RenderPipeline,
    line: wgpu::RenderPipeline,
}

impl Pipelines {
    pub fn new(device: &wgpu::Device) -> Self {
        Self {
            fill: gpu::pipeline(
                device,
                gpu::SHADER,
                gpu::Pipeline::OverlayFill,
                gpu::DEPTH_STENCIL,
            ),
            line: gpu::pipeline(
                device,
                gpu::SHADER,
                gpu::Pipeline::OverlayLine,
                gpu::DEPTH_STENCIL,
            ),
        }
    }

    pub fn upload(
        &self,
        device: &wgpu::Device,
        source: &Overlay,
        doc: &Document,
        world_lines: &wgpu::RenderPipeline,
    ) -> Result<Marks, String> {
        let framing = framing(doc, source)?;
        let upload = |pipeline, vertices: &[[f32; 3]], color| {
            objects::Object::new(device, pipeline, vertices, Node::Model, color)
                .map_err(|error| format!("Не удалось загрузить подсветку: {error}"))
        };
        let mut guides = Vec::new();
        for (points, color) in [
            (&source.fixture, [1.0, 0.57, 0.37]),
            (&source.links, [0.15, 0.78, 0.96]),
            (&source.approaches, [0.36, 0.93, 0.58]),
            (&source.construction, [0.31, 1.0, 0.81]),
        ] {
            if !points.is_empty() {
                guides.push(upload(world_lines, points, color)?);
            }
        }
        Ok(Marks {
            fill: upload(&self.fill, &source.fill, [0.19, 0.49, 0.90])?,
            edges: upload(&self.line, &source.edges, [0.45, 0.77, 1.0])?,
            cuts: upload(&self.line, &source.cuts, [1.0, 0.72, 0.32])?,
            framing,
            guides,
        })
    }

    pub fn draw<'a>(
        &'a self,
        pass: &mut wgpu::RenderPass<'a>,
        marks: &'a Marks,
        world_lines: &'a wgpu::RenderPipeline,
    ) {
        // Only pixels where the selected triangles match the solid depth admit marks.
        pass.set_stencil_reference(1);
        pass.set_pipeline(&self.fill);
        marks.fill.draw(pass, marks.fill.count);
        pass.set_pipeline(&self.line);
        for line in [&marks.edges, &marks.cuts] {
            line.draw_instances(pass, line.count, 5);
        }
        // World lines test solid depth but neither read the face stencil nor
        // write depth. A centroid can be in a hole, a jaw outside the part.
        if !marks.guides.is_empty() {
            pass.set_pipeline(world_lines);
            for guide in &marks.guides {
                guide.draw(pass, guide.count);
            }
        }
    }
}

pub struct Marks {
    fill: objects::Object,
    edges: objects::Object,
    cuts: objects::Object,
    guides: Vec<objects::Object>,
    pub framing: Option<Box<Document>>,
}

impl Marks {
    pub fn update(
        &self,
        queue: &wgpu::Queue,
        camera: &Camera,
        model: Mat4,
        scene: &Scene,
    ) -> Result<(), String> {
        for object in [&self.fill, &self.edges, &self.cuts]
            .into_iter()
            .chain(&self.guides)
        {
            object.update(queue, camera, model, scene.size)?;
        }
        Ok(())
    }
}

pub enum Content {
    Marks(Marks),
    Isolated {
        meshes: Vec<objects::Object>,
        grid: objects::Object,
    },
}

pub struct Cache {
    revision: u64,
    source: Weak<Overlay>,
    pub content: Content,
}

impl Cache {
    pub fn new(revision: u64, source: &Arc<Overlay>, content: Content) -> Self {
        Self {
            revision,
            source: Arc::downgrade(source),
            content,
        }
    }

    pub fn matches(&self, revision: u64, source: &Arc<Overlay>) -> bool {
        self.revision == revision && std::ptr::eq(self.source.as_ptr(), Arc::as_ptr(source))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_expands_framing_without_adding_stock() {
        let doc = crate::surfaces::demo();
        let mut source = Overlay::default();
        assert!(framing(&doc, &source).unwrap().is_none());
        source.fixture = vec![[120., 0., 6.], [120., 0., -4.]];
        let frame = framing(&doc, &source).unwrap().unwrap();
        assert!(frame.radius > 120. && frame.radius > doc.radius);
        assert_eq!(frame.center, doc.center);
        assert!(frame.meshes.is_empty());
        assert_eq!(doc.meshes.len(), 1);
        source.construction.push([f32::NAN; 3]);
        assert!(framing(&doc, &source).is_err());
    }

    #[test]
    fn mixed_or_truncated_overlays_are_refused_before_upload() {
        let mut source = Overlay {
            fixture: vec![[0.; 3]; 2],
            ..Overlay::default()
        };
        assert!(validate(&source).is_ok());
        source.construction.push([0.; 3]);
        assert!(validate(&source).is_err());
        source.construction.push([1.; 3]);
        assert!(validate(&source).is_err());
        source.construction.clear();
        source.cuts = vec![[0.; 3]; 2];
        source.fill = vec![[0.; 3]; 3];
        assert!(validate(&source).is_err());
        source.fixture.clear();
        assert!(validate(&source).is_ok());
        source.isolated = Some(crate::surfaces::demo());
        assert!(validate(&source).is_err());
    }

    #[test]
    fn checked_fixture_needs_both_motion_layers_and_cuts() {
        let mut source = Overlay {
            fixture: vec![[0.; 3]; 2],
            cuts: vec![[0.; 3]; 2],
            fill: vec![[0.; 3]; 3],
            checked_fixture: true,
            ..Overlay::default()
        };
        assert!(validate(&source).is_err());
        source.links = vec![[0.; 3]; 2];
        assert!(validate(&source).is_err());
        source.approaches = vec![[0.; 3]; 2];
        assert!(validate(&source).is_ok());
        source.cuts.clear();
        assert!(validate(&source).is_err());
    }
}
