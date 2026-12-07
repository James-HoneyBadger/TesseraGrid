//! PNG snapshot and animated GIF rendering.

use std::path::{Path, PathBuf};

use image::codecs::gif::{GifEncoder, Repeat};
use image::{Delay, Frame, ImageBuffer, Rgb, Rgba, RgbaImage};

use crate::core::Grid;

/// Largest image, in pixels, that an export may produce.
///
/// A 1000×1000 grid at 64 px per cell would be 64000×64000 pixels — about 12 GB
/// for the RGB buffer, which aborts the process on allocation failure. Refusing
/// up front turns that into an actionable message.
pub const MAX_EXPORT_PIXELS: u64 = 64 * 1024 * 1024;

/// Validate the requested image size before any buffer is allocated.
fn export_dimensions(grid_w: usize, grid_h: usize, cell_size: u32) -> Result<(u32, u32), String> {
    if cell_size == 0 {
        return Err("cell size must be at least 1 pixel".to_owned());
    }
    let w = u64::try_from(grid_w).unwrap_or(u64::MAX) * u64::from(cell_size);
    let h = u64::try_from(grid_h).unwrap_or(u64::MAX) * u64::from(cell_size);
    let pixels = w.saturating_mul(h);
    if pixels > MAX_EXPORT_PIXELS {
        return Err(format!(
            "{}×{} pixels is over the {} MP export limit; \
             use a smaller cell size ({}×{} grid at {} px/cell)",
            w,
            h,
            MAX_EXPORT_PIXELS / (1024 * 1024),
            grid_w,
            grid_h,
            cell_size
        ));
    }
    Ok((
        u32::try_from(w).map_err(|_| "image width is too large".to_owned())?,
        u32::try_from(h).map_err(|_| "image height is too large".to_owned())?,
    ))
}

/// RGB colour for each cell state (used for image export).
pub fn cell_color_rgb(state: u8) -> [u8; 3] {
    match state {
        0 => [18, 18, 26],
        1 => [220, 220, 255],
        2 => [255, 80, 80],
        3 => [255, 160, 0],
        4 => [240, 240, 0],
        5 => [0, 220, 100],
        6 => [60, 140, 255],
        7 => [200, 80, 255],
        8 => [140, 140, 160],
        _ => [100, 100, 120],
    }
}

/// Write a sibling `.<name>.part` file, then move it over `path` on success.
///
/// Writing directly to the target used to leave a truncated file behind when
/// encoding failed halfway through (disk full, interrupted save). A temporary
/// sibling plus an atomic rename means the target either appears complete or
/// not at all.
fn finalize_atomic(tmp: &Path, path: &Path, result: Result<(), String>) -> Result<(), String> {
    match result {
        Ok(()) => std::fs::rename(tmp, path).map_err(|err| {
            let _ = std::fs::remove_file(tmp);
            format!("cannot move {} into place: {err}", path.display())
        }),
        Err(err) => {
            let _ = std::fs::remove_file(tmp);
            Err(err)
        }
    }
}

fn temp_sibling(path: &Path) -> PathBuf {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("export");
    path.with_file_name(format!(".{name}.part"))
}

/// Export the grid as a PNG file at `path`.
pub fn export_png(grid: &Grid, cell_size: u32, path: &Path) -> Result<(), String> {
    let (w, h) = export_dimensions(grid.width, grid.height, cell_size)?;
    let mut img: ImageBuffer<Rgb<u8>, Vec<u8>> = ImageBuffer::new(w, h);

    for gy in 0..grid.height {
        for gx in 0..grid.width {
            let color = cell_color_rgb(grid.get(gy, gx));
            let rgb = Rgb(color);
            let px = (gx as u32) * cell_size;
            let py = (gy as u32) * cell_size;
            for dy in 0..cell_size {
                for dx in 0..cell_size {
                    img.put_pixel(px + dx, py + dy, rgb);
                }
            }
        }
    }

    let tmp = temp_sibling(path);
    let result = img
        .save_with_format(&tmp, image::ImageFormat::Png)
        .map_err(|e| e.to_string());
    finalize_atomic(&tmp, path, result)
}

/// Export a sequence of grid snapshots as an animated GIF.
///
/// `frames`    — each element is a flat `Vec<u8>` of cell states (row-major).
/// `delay_ms`  — frame delay in milliseconds (e.g. 100 = 10 fps).
pub fn export_gif(
    frames: &[Vec<u8>],
    grid_w: usize,
    grid_h: usize,
    cell_size: u32,
    delay_ms: u32,
    path: &Path,
) -> Result<(), String> {
    use std::fs::File;
    use std::io::BufWriter;

    if frames.is_empty() {
        return Err("No frames to export".into());
    }

    let (w, h) = export_dimensions(grid_w, grid_h, cell_size)?;
    let tmp = temp_sibling(path);

    let result = (|| -> Result<(), String> {
        let file = File::create(&tmp).map_err(|e| e.to_string())?;
        let writer = BufWriter::new(file);
        let mut encoder = GifEncoder::new_with_speed(writer, 10);
        encoder
            .set_repeat(Repeat::Infinite)
            .map_err(|e| e.to_string())?;

        let delay = Delay::from_numer_denom_ms(delay_ms, 1);

        for cells in frames {
            let mut img = RgbaImage::new(w, h);
            for gy in 0..grid_h {
                for gx in 0..grid_w {
                    let state = cells.get(gy * grid_w + gx).copied().unwrap_or(0);
                    let [r, g, b] = cell_color_rgb(state);
                    let px = (gx as u32) * cell_size;
                    let py = (gy as u32) * cell_size;
                    for dy in 0..cell_size {
                        for dx in 0..cell_size {
                            img.put_pixel(px + dx, py + dy, Rgba([r, g, b, 255]));
                        }
                    }
                }
            }
            encoder
                .encode_frame(Frame::from_parts(img, 0, 0, delay))
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    })();

    finalize_atomic(&tmp, path, result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oversized_images_are_rejected_before_allocating() {
        // 1000x1000 at 64 px/cell is 12 GB of pixels.
        let err = export_dimensions(1000, 1000, 64).expect_err("must be rejected");
        assert!(err.contains("export limit"), "{err}");

        // The engine maximum at the maximum cell size is far past any budget.
        let err = export_dimensions(4096, 4096, 64).expect_err("must be rejected");
        assert!(err.contains("export limit"), "{err}");
    }

    #[test]
    fn reasonable_images_are_accepted() {
        assert_eq!(export_dimensions(100, 80, 4).unwrap(), (400, 320));
        assert_eq!(export_dimensions(1, 1, 1).unwrap(), (1, 1));
        assert!(export_dimensions(10, 10, 0).is_err(), "zero cell size");
    }

    fn scratch_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("tessera-export-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create scratch dir");
        dir
    }

    #[test]
    fn a_successful_png_export_leaves_only_the_final_file() {
        let dir = scratch_dir("png-ok");
        let path = dir.join("out.png");
        let mut grid = Grid::new(3, 2);
        grid.set(0, 1, 1);
        export_png(&grid, 2, &path).expect("export succeeds");
        assert!(path.exists(), "final file exists");
        assert!(
            !dir.join(".out.png.part").exists(),
            "no temporary file is left behind"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_failed_png_export_leaves_no_file_at_the_target() {
        let dir = scratch_dir("png-fail");
        let missing = dir.join("no-such-dir").join("out.png");
        let mut grid = Grid::new(2, 2);
        grid.set(0, 0, 1);
        assert!(export_png(&grid, 2, &missing).is_err());
        assert!(!missing.exists(), "the target must not appear");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_empty_gif_is_rejected_without_touching_the_target() {
        let dir = scratch_dir("gif-empty");
        let path = dir.join("out.gif");
        let err = export_gif(&[], 2, 2, 1, 100, &path).expect_err("no frames");
        assert!(err.contains("No frames"), "{err}");
        assert!(!path.exists(), "the target must not appear");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_successful_gif_export_leaves_only_the_final_file() {
        let dir = scratch_dir("gif-ok");
        let path = dir.join("out.gif");
        let frame = vec![1u8, 0, 0, 0];
        export_gif(&[frame.clone(), frame], 2, 2, 1, 100, &path).expect("export succeeds");
        assert!(path.exists(), "final file exists");
        assert!(
            !dir.join(".out.gif.part").exists(),
            "no temporary file is left behind"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
