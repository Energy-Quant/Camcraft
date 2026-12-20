//! Draft operations over geometry decoded by Photon 9ef8e1b.

use photon_cam::model::MAX_IMPORT_BYTES;
use photon_cam::{Document, Error, Mode, Object, Operation, Result, Shape, io};
use std::{path::Path, sync::Arc};

const MM_PER_PX: f64 = 25.4 / 96.0;

pub(super) fn svg(path: &Path) -> Result<Document> {
    let data = io::read_bounded(path, MAX_IMPORT_BYTES)?;
    let drafts = io::svg::import_svg(&data)?;
    let mut doc = Document::new("Импорт SVG · черновик");
    for (index, draft) in drafts.into_iter().enumerate() {
        let id = 2 * index as u64 + 1;
        add(
            &mut doc,
            Object {
                id,
                name: format!("Черновик SVG · {}", draft.name),
                origin: draft.origin,
                size: draft.size,
                shape: draft.shape,
            },
            Mode::Engrave,
            0.3,
        );
    }
    Ok(doc)
}

pub(super) fn png(path: &Path) -> Result<Document> {
    let data = io::read_bounded(path, MAX_IMPORT_BYTES)?;
    let (width, height, gray) = io::png::import_png(&data)?;
    let (pitch, scale) = png_pitch(&data)?;
    let mut doc = Document::new(format!("Импорт PNG · черновик ({scale})"));
    add(
        &mut doc,
        Object {
            id: 1,
            name: format!("Черновик растра · {width}×{height} px ({scale})"),
            origin: [0.0, 0.0],
            size: [f64::from(width) * pitch[0], f64::from(height) * pitch[1]],
            shape: Shape::Raster {
                width,
                height,
                gray: Arc::new(gray),
            },
        },
        Mode::Raster,
        pitch[1],
    );
    Ok(doc)
}

fn add(doc: &mut Document, object: Object, mode: Mode, spacing_mm: f64) {
    for axis in 0..2 {
        doc.bed_mm[axis] = doc.bed_mm[axis].max(object.origin[axis] + object.size[axis]);
    }
    doc.operations.push(Operation {
        id: object.id + 1,
        object_id: object.id,
        mode,
        speed_mm_s: 20.0,
        power_pct: 10.0,
        passes: 1,
        spacing_mm,
        angle_deg: 0.0,
        enabled: false,
        preset_provenance: None,
    });
    doc.objects.push(object);
}

// Photon's grayscale decoder returns pixels only. Retain the physical pitch
// from PNG pHYs, or use a labeled draft scale when no physical unit is given.
fn png_pitch(data: &[u8]) -> Result<([f64; 2], &'static str)> {
    let mut chunks = data.get(8..).ok_or_else(png_metadata_error)?;
    let mut pitch = None;
    loop {
        let (header, rest) = chunks.split_at_checked(8).ok_or_else(png_metadata_error)?;
        let length = u32::from_be_bytes([header[0], header[1], header[2], header[3]]) as usize;
        let (payload, tail) = rest
            .split_at_checked(length)
            .ok_or_else(png_metadata_error)?;
        chunks = tail.get(4..).ok_or_else(png_metadata_error)?;
        match &header[4..] {
            b"IDAT" => return Ok(pitch.unwrap_or(([MM_PER_PX; 2], "масштаб 96 dpi"))),
            b"acTL" => return Err(Error::Format("PNG: анимация не поддерживается".into())),
            b"pHYs" => {
                let [a, b, c, d, e, f, g, h, unit] = *payload else {
                    return Err(png_metadata_error());
                };
                let x = f64::from(u32::from_be_bytes([a, b, c, d]));
                let y = f64::from(u32::from_be_bytes([e, f, g, h]));
                if x == 0.0 || y == 0.0 || pitch.is_some() {
                    return Err(png_metadata_error());
                }
                pitch = Some(match unit {
                    1 => ([1000.0 / x, 1000.0 / y], "масштаб файла"),
                    0 => ([MM_PER_PX, MM_PER_PX * (x / y)], "96 dpi по X"),
                    _ => return Err(png_metadata_error()),
                });
            }
            _ => {}
        }
    }
}

fn png_metadata_error() -> Error {
    Error::Format("PNG: некорректные данные о размере пикселя".into())
}
