//! Импорт PNG в растр: строгие лимиты декодера до выделения памяти,
//! компоновка прозрачных пикселей на белом. Строка 0 результата — верхняя
//! строка пикселей образа.

use crate::model::*;

pub fn import_png(data: &[u8]) -> Result<(u32, u32, Vec<u8>)> {
    if data.len() > MAX_FILE_BYTES {
        return Err(Error::Limit("размера входного файла (8 МиБ)"));
    }
    let mut reader = image::ImageReader::new(std::io::Cursor::new(data));
    reader = reader
        .with_guessed_format()
        .map_err(|e| Error::Format(format!("PNG: {e}")))?;
    if reader.format() != Some(image::ImageFormat::Png) {
        return err_not_png();
    }
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_RASTER_SIDE);
    limits.max_image_height = Some(MAX_RASTER_SIDE);
    limits.max_alloc = Some(MAX_RASTER_AREA * 4 + 1024);
    reader.limits(limits);
    let img = reader
        .decode()
        .map_err(|e| Error::Format(format!("PNG: {e}")))?;
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    if w == 0 || h == 0 {
        return Err(Error::Degenerate("PNG нулевого размера".into()));
    }
    // компоновка на белом и перевод в яркость
    let mut gray = Vec::with_capacity((w * h) as usize);
    for px in rgba.pixels() {
        let a = px[3] as f64 / 255.0;
        let blend = |c: u8| c as f64 * a + 255.0 * (1.0 - a);
        let (r, g, b) = (blend(px[0]), blend(px[1]), blend(px[2]));
        let lum = (0.2126 * r + 0.7152 * g + 0.0722 * b)
            .round()
            .clamp(0.0, 255.0);
        gray.push(lum as u8);
    }
    Ok((w, h, gray))
}

fn err_not_png<T>() -> Result<T> {
    Err(Error::Format("файл не PNG".into()))
}
