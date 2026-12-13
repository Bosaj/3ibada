//! The 3ibada mark: a mishkat, the light-niche of the Verse of Light (24:35).
//!
//! A Maghribi pointed horseshoe arch, the outline of a mihrab, holds a disc of light.
//! The arch says "prayer and its direction", the disc says "the sun's hour", which is
//! what a prayer timetable is. No crescent, dome or minaret: the stock symbols of
//! every other prayer app.
//!
//! Geometry lives here once, on a 100-unit square, and feeds every surface: the
//! Studio masthead (Direct2D), the tray and window icons (rasterised below), the
//! exe's .ico file and docs/logo.svg.
//!
//! Construction, on the 100-unit square: an alfiz, the rectangular frame Moroccan gates
//! put around their arches, from (14, 6) to (86, 94). Inside it a pointed horseshoe arch:
//! two circles of radius 24 whose centres sit 4 units either side of the axis at y = 40.
//! Each arc runs from 25 degrees below its horizontal diameter (the horseshoe return) up to
//! where it meets the axis. The jambs drop straight to the bottom of the frame. The light
//! hangs in the head of the arch, where the lamp hangs in a mihrab.
//! At 24 px and below the frame is left out so the doorway stays legible.
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub const R: f32 = 24.0;
pub const OFFSET: f32 = 4.0;
pub const CY: f32 = 40.0;
pub const RETURN_DEG: f32 = 25.0;
/// The alfiz: left, top, right, bottom.
pub const FRAME: (f32, f32, f32, f32) = (14.0, 6.0, 86.0, 94.0);
pub const STROKE: f32 = 7.0;
pub const FRAME_STROKE: f32 = 4.5;
/// The light: centre and radius.
pub const SUN: (f32, f32, f32) = (50.0, 47.0, 9.0);
/// Night sky of the icon plate, and the saffron of the mark.
pub const PLATE: u32 = 0x1B2048;
pub const SAFFRON: u32 = 0xF2B632;

/// The doorway as an open polyline: up the left jamb, over the arch, down the right jamb.
pub fn arch() -> Vec<(f32, f32)> {
    let cl = 50.0 + OFFSET;
    let start = (180.0 - RETURN_DEG).to_radians();
    // Where the left circle meets the axis, on its upper half (y grows downwards).
    let top = 2.0 * std::f32::consts::PI - (-OFFSET / R).acos();
    let n = 32;
    let left: Vec<(f32, f32)> = (0..=n).map(|i| {
        let a = start + (top - start) * i as f32 / n as f32;
        (cl + R * a.cos(), CY + R * a.sin())
    }).collect();
    let mut pts = vec![(left[0].0, FRAME.3)];
    pts.extend(left.iter().copied());
    let right: Vec<(f32, f32)> = pts.iter().rev().skip(1).map(|&(x, y)| (100.0 - x, y)).collect();
    pts.extend(right);
    pts
}

fn frame() -> [(f32, f32); 4] {
    let (l, t, r, b) = FRAME;
    [(l, t), (r, t), (r, b), (l, b)]
}

fn seg_dist(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 0.0 { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
    let (qx, qy) = (a.0 + t * dx, a.1 + t * dy);
    ((p.0 - qx).powi(2) + (p.1 - qy).powi(2)).sqrt()
}

fn rgb(c: u32) -> (f32, f32, f32) { (((c >> 16) & 0xFF) as f32, ((c >> 8) & 0xFF) as f32, (c & 0xFF) as f32) }

/// Straight-alpha BGRA pixels, top row first. With `plate`, the mark sits on a
/// rounded night-blue square (icons); without, it is the bare saffron mark.
pub fn pixels(size: usize, plate: bool) -> Vec<u32> {
    let pts = arch();
    let fr = frame();
    let with_frame = size > 24;
    let ss = 4;
    // The mark fills 84 % of an icon plate, all of a bare canvas.
    let (scale, ox, oy) = match (plate, size > 24) { (false, _) => (1.0, 0.0, 0.0), (true, true) => (0.76, 12.0, 12.0), (true, false) => (0.92, 4.0, -0.6) };
    let corner = 22.0;
    let inside_plate = |x: f32, y: f32| {
        let cx = x.clamp(corner, 100.0 - corner);
        let cy = y.clamp(corner, 100.0 - corner);
        (x - cx).powi(2) + (y - cy).powi(2) <= corner * corner
    };
    // Thin marks vanish at 16 px: keep the stroke at least ~1.3 px wide.
    let px_unit = 100.0 / size as f32 / scale;
    let stroke = if with_frame { STROKE.max(1.3 * px_unit) } else { (STROKE * 1.5).max(1.6 * px_unit) };
    let fstroke = FRAME_STROKE.max(1.0 * px_unit);
    let (bg, fg) = (rgb(PLATE), rgb(SAFFRON));
    let mut out = vec![0u32; size * size];
    for py in 0..size {
        for px in 0..size {
            let (mut a, mut r, mut g, mut b) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
            for sy in 0..ss {
                for sx in 0..ss {
                    let u = (px as f32 + (sx as f32 + 0.5) / ss as f32) * 100.0 / size as f32;
                    let v = (py as f32 + (sy as f32 + 0.5) / ss as f32) * 100.0 / size as f32;
                    // Mark coordinates.
                    let (mx, my) = ((u - ox) / scale, (v - oy) / scale);
                    let sun_r = if with_frame { SUN.2 } else { SUN.2 * 1.25 };
                    let on_mark = (my <= FRAME.3 + if with_frame { fstroke / 2.0 } else { 0.0 } && pts.windows(2).any(|w| seg_dist((mx, my), w[0], w[1]) <= stroke / 2.0))
                        || (with_frame && (0..4).any(|i| seg_dist((mx, my), fr[i], fr[(i + 1) % 4]) <= fstroke / 2.0))
                        || (mx - SUN.0).powi(2) + (my - SUN.1).powi(2) <= sun_r * sun_r;
                    let col = if on_mark { Some(fg) } else if plate && inside_plate(u, v) { Some(bg) } else { None };
                    if let Some(c) = col { a += 1.0; r += c.0; g += c.1; b += c.2; }
                }
            }
            if a == 0.0 { continue; }
            let n = (ss * ss) as f32;
            let alpha = (a / n * 255.0).round() as u32;
            let (r, g, b) = ((r / a).round() as u32, (g / a).round() as u32, (b / a).round() as u32);
            out[py * size + px] = (alpha << 24) | (r << 16) | (g << 8) | b;
        }
    }
    out
}

/// An HICON of the plated mark, for windows and the notification area.
pub fn hicon(size: usize) -> HICON {
    let straight = pixels(size, true);
    // CreateIconIndirect wants premultiplied alpha in a 32-bit colour bitmap.
    let px: Vec<u32> = straight.iter().map(|&p| {
        let a = p >> 24;
        let m = |s: u32| (((p >> s) & 0xFF) * a / 255) << s;
        (a << 24) | m(16) | m(8) | m(0)
    }).collect();
    unsafe {
        let color = CreateBitmap(size as i32, size as i32, 1, 32, Some(px.as_ptr() as *const _));
        let mask = CreateBitmap(size as i32, size as i32, 1, 1, None);
        let info = ICONINFO { fIcon: true.into(), xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color };
        let icon = CreateIconIndirect(&info).unwrap_or_default();
        let _ = DeleteObject(color.into());
        let _ = DeleteObject(mask.into());
        icon
    }
}

/// Write a multi-size .ico (BMP entries, straight alpha). Used once to make res/app.ico:
/// `3ibada.exe --write-ico res\app.ico`.
pub fn write_ico(path: &std::path::Path) -> std::io::Result<()> {
    let sizes = [16usize, 20, 24, 32, 40, 48, 64, 96, 128, 256];
    let mut images: Vec<Vec<u8>> = Vec::new();
    for &s in &sizes {
        let px = pixels(s, true);
        // Large entries as PNG (Windows Vista and later read them): a 256 px bitmap
        // would add a quarter of a megabyte to the exe.
        if s >= 64 {
            let tmp = path.with_extension(format!("{s}.tmp.png"));
            png(&tmp, s, &px)?;
            images.push(std::fs::read(&tmp)?);
            let _ = std::fs::remove_file(&tmp);
            continue;
        }
        let mut d = Vec::new();
        let le32 = |d: &mut Vec<u8>, v: u32| d.extend_from_slice(&v.to_le_bytes());
        le32(&mut d, 40); le32(&mut d, s as u32); le32(&mut d, (s * 2) as u32);
        d.extend_from_slice(&1u16.to_le_bytes()); d.extend_from_slice(&32u16.to_le_bytes());
        for _ in 0..6 { le32(&mut d, 0); }
        for y in (0..s).rev() { for x in 0..s { d.extend_from_slice(&px[y * s + x].to_le_bytes()); } }
        let mask_row = s.div_ceil(32) * 4;
        d.extend(std::iter::repeat_n(0u8, mask_row * s));
        images.push(d);
    }
    let mut f = Vec::new();
    f.extend_from_slice(&[0, 0, 1, 0]);
    f.extend_from_slice(&(sizes.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * sizes.len();
    for (i, &s) in sizes.iter().enumerate() {
        let b = if s >= 256 { 0u8 } else { s as u8 };
        f.extend_from_slice(&[b, b, 0, 0]);
        f.extend_from_slice(&1u16.to_le_bytes());
        f.extend_from_slice(&32u16.to_le_bytes());
        f.extend_from_slice(&(images[i].len() as u32).to_le_bytes());
        f.extend_from_slice(&(offset as u32).to_le_bytes());
        offset += images[i].len();
    }
    for im in images { f.extend_from_slice(&im); }
    std::fs::write(path, f)
}

/// Encode straight-alpha BGRA pixels as a PNG file with WIC.
fn png(path: &std::path::Path, size: usize, px: &[u32]) -> std::io::Result<()> {
    use windows::core::HSTRING;
    use windows::Win32::Graphics::Imaging::*;
    use windows::Win32::System::Com::*;
    let e = |x: windows::core::Error| std::io::Error::other(x.message());
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).map_err(e)?;
        let enc = wic.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null()).map_err(e)?;
        let stream = wic.CreateStream().map_err(e)?;
        stream.InitializeFromFilename(&HSTRING::from(path.to_string_lossy().as_ref()), windows::Win32::Foundation::GENERIC_WRITE.0).map_err(e)?;
        enc.Initialize(&stream, WICBitmapEncoderNoCache).map_err(e)?;
        let mut frame: Option<IWICBitmapFrameEncode> = None;
        enc.CreateNewFrame(&mut frame, std::ptr::null_mut()).map_err(e)?;
        let fe = frame.ok_or_else(|| std::io::Error::other("no frame"))?;
        fe.Initialize(None).map_err(e)?;
        fe.SetSize(size as u32, size as u32).map_err(e)?;
        let mut fmt = GUID_WICPixelFormat32bppBGRA;
        fe.SetPixelFormat(&mut fmt).map_err(e)?;
        let bytes: Vec<u8> = px.iter().flat_map(|p| p.to_le_bytes()).collect();
        fe.WritePixels(size as u32, (size * 4) as u32, &bytes).map_err(e)?;
        fe.Commit().map_err(e)?;
        enc.Commit().map_err(e)?;
    }
    Ok(())
}

/// The same mark as SVG, for the README and the download page.
pub fn svg(plate: bool) -> String {
    let d: String = arch().iter().enumerate().map(|(i, (x, y))| format!("{}{:.2} {:.2}", if i == 0 { "M" } else { " L" }, x, y)).collect();
    let (l, t, r, b) = FRAME;
    let body = format!(
        "<rect x=\"{l}\" y=\"{t}\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"#F2B632\" stroke-width=\"{FRAME_STROKE}\"/><path d=\"{d}\" fill=\"none\" stroke=\"#F2B632\" stroke-width=\"{STROKE}\"/><circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"#F2B632\"/>",
        r - l, b - t, SUN.0, SUN.1, SUN.2
    );
    if plate {
        format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 100 100\"><rect width=\"100\" height=\"100\" rx=\"22\" fill=\"#1B2048\"/><g transform=\"translate(12 12) scale(0.76)\">{body}</g></svg>\n")
    } else {
        format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"-2 -2 104 104\">{body}</svg>\n")
    }
}

/// Draw the mark in a box of `size` dips at (x, y). `light` is 0..1: how far the sun has
/// risen into the niche (the Studio animates it on open); 1 is the resting mark.
pub fn draw(c: &crate::gfx::Canvas, x: f32, y: f32, size: f32, col: crate::gfx::Rgb, light: f32) {
    let k = size / 100.0;
    let pts: Vec<(f32, f32)> = arch().iter().map(|(u, v)| (x + u * k, y + v * k)).collect();
    let fr: Vec<(f32, f32)> = frame().iter().map(|(u, v)| (x + u * k, y + v * k)).collect();
    c.outline(&fr, col, 1.0, FRAME_STROKE * k);
    c.polyline(&pts, col, 1.0, STROKE * k);
    let rise = (1.0 - light) * 14.0;
    c.disc_a(x + SUN.0 * k, y + (SUN.1 + rise) * k, SUN.2 * k * (0.75 + 0.25 * light), col, 0.35 + 0.65 * light);
}

/// The small mark for the pill and the lock-screen card: the doorway and its light, no
/// frame, heavier stroke. Centred on (cx, cy), `height` tall.
pub fn draw_small(c: &crate::gfx::Canvas, cx: f32, cy: f32, height: f32, col: crate::gfx::Rgb) {
    let k = height / (FRAME.3 - 16.0);
    let (x, y) = (cx - 50.0 * k, cy - (16.0 + FRAME.3) / 2.0 * k);
    let pts: Vec<(f32, f32)> = arch().iter().map(|(u, v)| (x + u * k, y + v * k)).collect();
    c.polyline(&pts, col, 1.0, (STROKE * 1.5 * k).max(1.6));
    c.disc(x + SUN.0 * k, y + SUN.1 * k, SUN.2 * 1.25 * k, col);
}

fn bmp(path: &std::path::Path, size: usize, px: &[u32]) -> std::io::Result<()> {
    let mut f = Vec::new();
    let data = size * size * 4;
    f.extend_from_slice(b"BM");
    f.extend_from_slice(&((54 + data) as u32).to_le_bytes());
    f.extend_from_slice(&[0, 0, 0, 0]);
    f.extend_from_slice(&54u32.to_le_bytes());
    f.extend_from_slice(&40u32.to_le_bytes());
    f.extend_from_slice(&(size as i32).to_le_bytes());
    f.extend_from_slice(&(-(size as i32)).to_le_bytes());
    f.extend_from_slice(&1u16.to_le_bytes());
    f.extend_from_slice(&32u16.to_le_bytes());
    f.extend_from_slice(&[0u8; 24]);
    for p in px { f.extend_from_slice(&p.to_le_bytes()); }
    std::fs::write(path, f)
}

/// Write every brand asset into `dir`: app.ico, logo.svg, logo-plate.svg and BMP previews.
pub fn write_brand(dir: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    write_ico(&dir.join("app.ico"))?;
    std::fs::write(dir.join("logo.svg"), svg(false))?;
    std::fs::write(dir.join("logo-plate.svg"), svg(true))?;
    for (s, plate) in [(512usize, true), (512, false), (64, true), (32, true), (16, true)] {
        bmp(&dir.join(format!("logo-{s}{}.bmp", if plate { "-plate" } else { "" })), s, &pixels(s, plate))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn arch_is_symmetric_and_framed() {
        let p = super::arch();
        assert!(p.len() > 20);
        let first = p[0];
        let last = *p.last().unwrap();
        assert!((first.0 + last.0 - 100.0).abs() < 0.01 && (first.1 - last.1).abs() < 0.01);
        assert_eq!(first.1, super::FRAME.3, "jambs stand on the frame");
        // The arch is wider than its jambs (the horseshoe return) and stays inside the frame.
        let widest = p.iter().fold(100.0f32, |m, q| m.min(q.0));
        assert!(widest < first.0 && widest > super::FRAME.0 + 8.0);
        // Apex on the axis, near the top.
        let apex = p.iter().cloned().fold((0.0, 100.0), |m, q| if q.1 < m.1 { q } else { m });
        assert!((apex.0 - 50.0).abs() < 0.5 && apex.1 < 20.0, "{apex:?}");
    }
}
