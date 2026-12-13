//! Direct2D / DirectWrite drawing kit. Software rasteriser on purpose: a clock that
//! repaints once a minute must never wake the discrete GPU on a laptop.
use std::cell::RefCell;
use std::collections::HashMap;
use windows::core::{Interface, HSTRING};
use windows_numerics::Vector2;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::*;

pub type Rgb = u32;

#[derive(Clone, Copy)]
pub struct Pal {
    pub bg: Rgb,
    pub panel: Rgb,
    pub ink: Rgb,
    pub muted: Rgb,
    pub rule: Rgb,
    pub accent: Rgb,
    pub on_accent: Rgb,
    pub now: Rgb,
    pub field: Rgb,
}

/// "Departures board" palette: warm paper and ink, Majorelle blue, one saffron marker.
pub fn pal(dark: bool) -> Pal {
    if dark {
        Pal { bg: 0x0E0F12, panel: 0x16181C, ink: 0xEDE8DC, muted: 0x8D8A80, rule: 0x2A2D33, accent: 0x8E9BFF, on_accent: 0x0E0F12, now: 0xF2B632, field: 0x1D2025 }
    } else {
        Pal { bg: 0xF2EEE6, panel: 0xFBF9F4, ink: 0x15130F, muted: 0x6F695E, rule: 0xD6CFC0, accent: 0x2B35B0, on_accent: 0xFFFFFF, now: 0xD99A00, field: 0xFFFFFF }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Align { Left, Center, Right }

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Font {
    /// Segoe UI: interface text.
    Body,
    /// Bahnschrift: tabular numerals of the board.
    Display,
    /// Sitka Banner: Latin prayer names and the wordmark.
    Serif,
    /// Sakkal Majalla: Arabic prayer names (Naskh).
    Arabic,
    /// Aldhabi: the Maghribi-style Arabic wordmark only.
    Callig,
}

#[derive(Clone, Copy)]
pub struct Ts {
    pub size: f32,
    pub weight: i32,
    pub font: Font,
    pub align: Align,
    pub rtl: bool,
    /// Wrap words and align to the top: running text such as a hadith.
    pub wrap: bool,
}

impl Ts {
    pub fn new(size: f32) -> Ts { Ts { size, weight: 400, font: Font::Body, align: Align::Left, rtl: false, wrap: false } }
    pub fn wrap(mut self) -> Ts { self.wrap = true; self }
    pub fn bold(mut self) -> Ts { self.weight = 600; self }
    pub fn medium(mut self) -> Ts { self.weight = 500; self }
    pub fn light(mut self) -> Ts { self.weight = 300; self }
    pub fn display(mut self) -> Ts { self.font = Font::Display; self }
    pub fn serif(mut self) -> Ts { self.font = Font::Serif; self }
    pub fn arabic(mut self) -> Ts { self.font = Font::Arabic; self }
    pub fn callig(mut self) -> Ts { self.font = Font::Callig; self }
    pub fn center(mut self) -> Ts { self.align = Align::Center; self }
    pub fn right(mut self) -> Ts { self.align = Align::Right; self }
    pub fn rtl(mut self, on: bool) -> Ts { self.rtl = on; self }
    /// In RTL text, "left" means the start edge, which is the right side.
    fn key(&self) -> (u32, i32, Font, Align, bool, bool) { ((self.size * 10.0) as u32, self.weight, self.font, self.align, self.rtl, self.wrap) }
}

/// Bouazzi Maghribi (SIL Open Font License 1.1, see res/fonts/OFL.txt), compiled into
/// the exe so Arabic has a real Maghribi script on every PC.
static MAGHRIBI_TTF: &[u8] = include_bytes!("../res/fonts/BouazziMaghribi-Regular.ttf");
const MAGHRIBI_FAMILY: &str = "Bouazzi Maghribi";

/// Load the embedded font as a private collection (Windows 10 1703+). None on older
/// Windows, where Aldhabi (shipped with Windows 8+) stands in.
fn maghribi_collection(dw: &IDWriteFactory) -> Option<IDWriteFontCollection> {
    unsafe {
        let f5: IDWriteFactory5 = dw.cast().ok()?;
        let loader = f5.CreateInMemoryFontFileLoader().ok()?;
        f5.RegisterFontFileLoader(&loader).ok()?;
        let file = loader.CreateInMemoryFontFileReference(dw, MAGHRIBI_TTF.as_ptr() as *const _, MAGHRIBI_TTF.len() as u32, None).ok()?;
        let builder = f5.CreateFontSetBuilder().ok()?;
        builder.AddFontFile(&file).ok()?;
        let set = builder.CreateFontSet().ok()?;
        let coll = f5.CreateFontCollectionFromFontSet(&set).ok()?;
        coll.cast().ok()
    }
}

/// User font choice, shared with the lock-screen worker thread.
pub struct FontChoice { pub version: u32, pub arabic: String, pub latin: String, pub files: Vec<String> }
pub static FONTS: std::sync::Mutex<FontChoice> = std::sync::Mutex::new(FontChoice { version: 0, arabic: String::new(), latin: String::new(), files: Vec::new() });

pub fn set_fonts(arabic: &str, latin: &str, files: &[String]) {
    if let Ok(mut f) = FONTS.lock() {
        if f.arabic != arabic || f.latin != latin || f.files != files {
            f.version += 1;
            f.arabic = arabic.into();
            f.latin = latin.into();
            f.files = files.to_vec();
        }
    }
}

/// One private collection per DirectWrite factory: the embedded font plus the user's
/// files. Building a second custom collection on a factory broke the first, so a font
/// change gets a fresh isolated factory instead.
fn private_collection(dw: &IDWriteFactory, files: &[String]) -> Option<IDWriteFontCollection> {
    unsafe {
        let f5: IDWriteFactory5 = dw.cast().ok()?;
        let builder = f5.CreateFontSetBuilder().ok()?;
        let loader = f5.CreateInMemoryFontFileLoader().ok()?;
        f5.RegisterFontFileLoader(&loader).ok()?;
        let file = loader.CreateInMemoryFontFileReference(dw, MAGHRIBI_TTF.as_ptr() as *const _, MAGHRIBI_TTF.len() as u32, None).ok()?;
        builder.AddFontFile(&file).ok()?;
        for path in files {
            if let Ok(file) = f5.CreateFontFileReference(&HSTRING::from(path.as_str()), None) { let _ = builder.AddFontFile(&file); }
        }
        let set = builder.CreateFontSet().ok()?;
        f5.CreateFontCollectionFromFontSet(&set).ok()?.cast().ok()
    }
}

fn has_family(coll: &IDWriteFontCollection, name: &str) -> bool {
    let mut idx = 0u32;
    let mut exists = windows::core::BOOL::default();
    unsafe { coll.FindFamilyName(&HSTRING::from(name), &mut idx, &mut exists).is_ok() && exists.as_bool() }
}

fn family_name(fam: &IDWriteFontFamily) -> Option<String> {
    unsafe {
        let names = fam.GetFamilyNames().ok()?;
        let mut i = 0u32;
        let mut ok = windows::core::BOOL::default();
        let _ = names.FindLocaleName(&HSTRING::from("en-us"), &mut i, &mut ok);
        if !ok.as_bool() { i = 0; }
        let len = names.GetStringLength(i).ok()? as usize;
        let mut buf = vec![0u16; len + 1];
        names.GetString(i, &mut buf).ok()?;
        Some(String::from_utf16_lossy(&buf[..len]))
    }
}

pub struct Gfx {
    pub d2d: ID2D1Factory,
    pub dw: IDWriteFactory,
    maghribi: Option<IDWriteFontCollection>,
    files: Vec<String>,
    fonts_version: u32,
    arabic: String,
    latin: String,
    formats: HashMap<(u32, i32, Font, Align, bool, bool), IDWriteTextFormat>,
}

thread_local! { static GFX: RefCell<Option<Gfx>> = const { RefCell::new(None) }; }

pub fn with_gfx<R>(f: impl FnOnce(&mut Gfx) -> R) -> R {
    GFX.with(|g| {
        let mut g = g.borrow_mut();
        if g.is_none() {
            let d2d: ID2D1Factory = unsafe { D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None).expect("Direct2D") };
            let dw: IDWriteFactory = unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_ISOLATED).expect("DirectWrite") };
            let maghribi = maghribi_collection(&dw);
            *g = Some(Gfx { d2d, dw, maghribi, files: Vec::new(), fonts_version: 0, arabic: String::new(), latin: String::new(), formats: HashMap::new() });
        }
        f(g.as_mut().unwrap())
    })
}

impl Gfx {
    /// Pick up a font change made in Settings (any thread).
    fn sync_fonts(&mut self) {
        let Ok(f) = FONTS.lock() else { return };
        if f.version == self.fonts_version { return; }
        self.fonts_version = f.version;
        self.arabic = f.arabic.clone();
        self.latin = f.latin.clone();
        if f.files != self.files {
            self.files = f.files.clone();
            if let Ok(dw) = unsafe { DWriteCreateFactory::<IDWriteFactory>(DWRITE_FACTORY_TYPE_ISOLATED) } { self.dw = dw; }
            self.maghribi = private_collection(&self.dw, &self.files).or_else(|| maghribi_collection(&self.dw));
        }
        self.formats.clear();
    }

    /// Collection that holds `family`: the private one, or None for the system fonts.
    fn collection_for(&self, family: &str) -> Option<IDWriteFontCollection> {
        self.maghribi.as_ref().filter(|c| has_family(c, family)).cloned()
    }

    /// Font families for the picker: private fonts first, then installed ones.
    /// With `arabic_only`, only families that can draw Arabic letters.
    pub fn families(&mut self, arabic_only: bool) -> Vec<String> {
        self.sync_fonts();
        let mut out: Vec<String> = Vec::new();
        let mut sys: Option<IDWriteFontCollection> = None;
        unsafe { let _ = self.dw.GetSystemFontCollection(&mut sys, false); }
        for coll in [self.maghribi.clone(), sys].into_iter().flatten() {
            let n = unsafe { coll.GetFontFamilyCount() };
            let mut part: Vec<String> = Vec::new();
            for i in 0..n {
                let Ok(fam) = (unsafe { coll.GetFontFamily(i) }) else { continue };
                if arabic_only {
                    let ok = unsafe { fam.GetFirstMatchingFont(DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL) }
                        .ok().and_then(|f| unsafe { f.HasCharacter(0x0627) }.ok()).map(|b| b.as_bool()).unwrap_or(false);
                    if !ok { continue; }
                }
                if let Some(name) = family_name(&fam) { if !out.contains(&name) && !part.contains(&name) { part.push(name); } }
            }
            part.sort_by_key(|s| s.to_lowercase());
            out.extend(part);
        }
        out
    }

    /// A text format for an explicit family (picker previews).
    pub fn format_family(&mut self, family: &str, size: f32, rtl: bool, right: bool) -> Option<IDWriteTextFormat> {
        self.sync_fonts();
        let coll = self.collection_for(family);
        let fmt = unsafe { self.dw.CreateTextFormat(&HSTRING::from(family), coll.as_ref(), DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, size, &HSTRING::from("en-us")).ok()? };
        unsafe {
            let _ = fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
            let _ = fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
            if rtl { let _ = fmt.SetReadingDirection(DWRITE_READING_DIRECTION_RIGHT_TO_LEFT); }
            // Physical side: left unless asked for right; RTL leading is the right edge.
            let _ = fmt.SetTextAlignment(if right != rtl { DWRITE_TEXT_ALIGNMENT_TRAILING } else { DWRITE_TEXT_ALIGNMENT_LEADING });
        }
        Some(fmt)
    }

    fn format(&mut self, ts: &Ts) -> IDWriteTextFormat {
        self.sync_fonts();
        let key = ts.key();
        if let Some(f) = self.formats.get(&key) { return f.clone(); }
        // Arabic (right-to-left) text uses Aldhabi, the Maghribi-style face shipped with Windows.
        let maghribi = ts.rtl && ts.font != Font::Display;
        let maghribi = maghribi || matches!(ts.font, Font::Arabic | Font::Callig);
        let default_arabic = if self.maghribi.is_some() { MAGHRIBI_FAMILY } else { "Aldhabi" };
        let family: String = if maghribi {
            if self.arabic.is_empty() { default_arabic.into() } else { self.arabic.clone() }
        } else {
            match ts.font {
                Font::Body => "Segoe UI".into(),
                Font::Display => "Bahnschrift".into(),
                Font::Serif => if self.latin.is_empty() { "Sitka Banner".into() } else { self.latin.clone() },
                Font::Arabic | Font::Callig => default_arabic.into(),
            }
        };
        let family = family.as_str();
        let collection = self.collection_for(family);
        // The Maghribi faces are drawn small for their size; other Arabic fonts are not.
        let small_face = family == MAGHRIBI_FAMILY || family == "Aldhabi";
        let size = if maghribi && ts.font == Font::Body && small_face { ts.size * 1.42 } else { ts.size };
        let fmt = unsafe {
            self.dw
                .CreateTextFormat(&HSTRING::from(family), collection.as_ref(), DWRITE_FONT_WEIGHT(ts.weight), DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, size, &HSTRING::from("en-us"))
                .expect("text format")
        };
        unsafe {
            // Align is physical (left/right); in right-to-left text leading/trailing are mirrored.
            let a = match (ts.align, ts.rtl) {
                (Align::Center, _) => DWRITE_TEXT_ALIGNMENT_CENTER,
                (Align::Left, false) | (Align::Right, true) => DWRITE_TEXT_ALIGNMENT_LEADING,
                (Align::Right, false) | (Align::Left, true) => DWRITE_TEXT_ALIGNMENT_TRAILING,
            };
            let _ = fmt.SetTextAlignment(a);
            if ts.wrap {
                let _ = fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_NEAR);
                let _ = fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_WRAP);
            } else {
                let _ = fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                let _ = fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
            }
            if ts.rtl { let _ = fmt.SetReadingDirection(DWRITE_READING_DIRECTION_RIGHT_TO_LEFT); }
        }
        self.formats.insert(key, fmt.clone());
        fmt
    }
}

pub fn measure(text: &str, ts: Ts) -> f32 {
    with_gfx(|g| {
        let fmt = g.format(&ts);
        let wide: Vec<u16> = text.encode_utf16().collect();
        unsafe {
            let Ok(layout) = g.dw.CreateTextLayout(&wide, &fmt, 4000.0, 200.0) else { return 0.0 };
            let mut m = DWRITE_TEXT_METRICS::default();
            let _ = layout.GetMetrics(&mut m);
            m.width
        }
    })
}

/// Height of wrapped text laid out in a column of the given width.
pub fn measure_h(text: &str, ts: Ts, width: f32) -> f32 {
    let ts = ts.wrap();
    with_gfx(|g| {
        let fmt = g.format(&ts);
        let wide: Vec<u16> = text.encode_utf16().collect();
        unsafe {
            let Ok(layout) = g.dw.CreateTextLayout(&wide, &fmt, width.max(1.0), 100_000.0) else { return 0.0 };
            let mut m = DWRITE_TEXT_METRICS::default();
            let _ = layout.GetMetrics(&mut m);
            m.height
        }
    })
}

pub fn color(c: Rgb, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F { r: ((c >> 16) & 0xFF) as f32 / 255.0, g: ((c >> 8) & 0xFF) as f32 / 255.0, b: (c & 0xFF) as f32 / 255.0, a }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }

impl R {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> R { R { x, y, w, h } }
    pub fn contains(&self, px: f32, py: f32) -> bool { px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h }
    pub fn inset(&self, d: f32) -> R { R::new(self.x + d, self.y + d, (self.w - 2.0 * d).max(0.0), (self.h - 2.0 * d).max(0.0)) }
    pub fn right(&self) -> f32 { self.x + self.w }
    pub fn bottom(&self) -> f32 { self.y + self.h }
    fn d2d(&self) -> D2D_RECT_F { D2D_RECT_F { left: self.x, top: self.y, right: self.x + self.w, bottom: self.y + self.h } }
}

/// One window's render target.
pub struct Surface {
    hwnd: HWND,
    rt: Option<ID2D1HwndRenderTarget>,
    brush: Option<ID2D1SolidColorBrush>,
    pub dpi: f32,
    pub px: (u32, u32),
}

impl Surface {
    pub fn new(hwnd: HWND) -> Surface { Surface { hwnd, rt: None, brush: None, dpi: 96.0, px: (0, 0) } }

    pub fn set_dpi(&mut self, dpi: u32) {
        if (self.dpi - dpi as f32).abs() > 0.5 {
            self.dpi = dpi as f32;
            self.rt = None;
            self.brush = None;
        }
    }

    fn ensure(&mut self) -> bool {
        if self.rt.is_some() { return true; }
        let (w, h) = self.px;
        if w == 0 || h == 0 { return false; }
        let props = D2D1_RENDER_TARGET_PROPERTIES {
            r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
            pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_IGNORE },
            dpiX: self.dpi,
            dpiY: self.dpi,
            usage: D2D1_RENDER_TARGET_USAGE_NONE,
            minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
        };
        let hp = D2D1_HWND_RENDER_TARGET_PROPERTIES { hwnd: self.hwnd, pixelSize: D2D_SIZE_U { width: w, height: h }, presentOptions: D2D1_PRESENT_OPTIONS_NONE };
        let hwnd_rt = with_gfx(|g| unsafe { g.d2d.CreateHwndRenderTarget(&props, &hp) });
        match hwnd_rt {
            Ok(rt) => {
                self.brush = unsafe { rt.CreateSolidColorBrush(&color(0, 1.0), None).ok() };
                self.rt = Some(rt);
                self.brush.is_some()
            }
            Err(_) => false,
        }
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        self.px = (w.max(1), h.max(1));
        if let Some(rt) = &self.rt {
            unsafe { let _ = rt.Resize(&D2D_SIZE_U { width: self.px.0, height: self.px.1 }); }
        }
    }

    /// Size in device-independent pixels.
    pub fn dip(&self) -> (f32, f32) { (self.px.0 as f32 * 96.0 / self.dpi, self.px.1 as f32 * 96.0 / self.dpi) }

    pub fn draw(&mut self, f: impl FnOnce(&Canvas)) {
        if !self.ensure() { return; }
        let (rt, brush) = (self.rt.clone().unwrap(), self.brush.clone().unwrap());
        unsafe { rt.BeginDraw(); }
        f(&Canvas { rt: &rt, brush: &brush, mirror: std::cell::Cell::new(0.0) });
        let r = unsafe { rt.EndDraw(None, None) };
        if let Err(e) = r {
            if e.code().0 as u32 == 0x8899000C { // D2DERR_RECREATE_TARGET
                self.rt = None;
                self.brush = None;
            }
        }
    }
}

/// A window drawn with per-pixel alpha: Direct2D renders into a 32-bit DIB with
/// premultiplied alpha, and UpdateLayeredWindow composes it over whatever is behind,
/// so the taskbar shows through the empty parts. The window needs WS_EX_LAYERED.
pub struct Layered {
    hwnd: HWND,
    rt: Option<ID2D1DCRenderTarget>,
    brush: Option<ID2D1SolidColorBrush>,
    dc: windows::Win32::Graphics::Gdi::HDC,
    bmp: windows::Win32::Graphics::Gdi::HBITMAP,
    old: windows::Win32::Graphics::Gdi::HGDIOBJ,
    dib: (u32, u32),
    pub dpi: f32,
    pub px: (u32, u32),
}

impl Layered {
    pub fn new(hwnd: HWND) -> Layered {
        Layered { hwnd, rt: None, brush: None, dc: Default::default(), bmp: Default::default(), old: Default::default(), dib: (0, 0), dpi: 96.0, px: (0, 0) }
    }

    pub fn set_dpi(&mut self, dpi: u32) {
        if (self.dpi - dpi as f32).abs() > 0.5 { self.dpi = dpi as f32; self.rt = None; self.brush = None; }
    }

    pub fn resize(&mut self, w: u32, h: u32) { self.px = (w.max(1), h.max(1)); }

    pub fn dip(&self) -> (f32, f32) { (self.px.0 as f32 * 96.0 / self.dpi, self.px.1 as f32 * 96.0 / self.dpi) }

    fn free_dib(&mut self) {
        use windows::Win32::Graphics::Gdi::*;
        unsafe {
            if !self.dc.is_invalid() {
                SelectObject(self.dc, self.old);
                let _ = DeleteObject(self.bmp.into());
                let _ = DeleteDC(self.dc);
            }
        }
        self.dc = Default::default();
        self.dib = (0, 0);
    }

    fn ensure(&mut self) -> bool {
        use windows::Win32::Graphics::Gdi::*;
        let (w, h) = self.px;
        if w == 0 || h == 0 { return false; }
        if self.dib != (w, h) {
            self.free_dib();
            unsafe {
                let dc = CreateCompatibleDC(None);
                if dc.is_invalid() { return false; }
                let bi = BITMAPINFO {
                    bmiHeader: BITMAPINFOHEADER {
                        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                        biWidth: w as i32, biHeight: -(h as i32), biPlanes: 1, biBitCount: 32,
                        biCompression: BI_RGB.0, ..Default::default()
                    },
                    ..Default::default()
                };
                let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
                let Ok(bmp) = CreateDIBSection(Some(dc), &bi, DIB_RGB_COLORS, &mut bits, None, 0) else { let _ = DeleteDC(dc); return false };
                self.old = SelectObject(dc, bmp.into());
                self.dc = dc;
                self.bmp = bmp;
                self.dib = (w, h);
            }
        }
        if self.rt.is_none() {
            let props = D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
                pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                dpiX: self.dpi,
                dpiY: self.dpi,
                usage: D2D1_RENDER_TARGET_USAGE_NONE,
                minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
            };
            let Ok(rt) = with_gfx(|g| unsafe { g.d2d.CreateDCRenderTarget(&props) }) else { return false };
            unsafe { rt.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE); }
            self.brush = unsafe { rt.CreateSolidColorBrush(&color(0, 1.0), None).ok() };
            self.rt = Some(rt);
        }
        self.brush.is_some()
    }

    /// Draw and show the window at screen position (x, y).
    pub fn draw(&mut self, x: i32, y: i32, f: impl FnOnce(&Canvas)) {
        use windows::Win32::Graphics::Gdi::*;
        use windows::Win32::UI::WindowsAndMessaging::{UpdateLayeredWindow, ULW_ALPHA};
        if !self.ensure() { return; }
        let (rt, brush) = (self.rt.clone().unwrap(), self.brush.clone().unwrap());
        let (w, h) = self.px;
        unsafe {
            let rc = RECT { left: 0, top: 0, right: w as i32, bottom: h as i32 };
            if rt.BindDC(self.dc, &rc).is_err() { self.rt = None; return; }
            rt.BeginDraw();
            rt.Clear(Some(&D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 0.0 }));
            f(&Canvas { rt: &rt, brush: &brush, mirror: std::cell::Cell::new(0.0) });
            if rt.EndDraw(None, None).is_err() { self.rt = None; self.brush = None; return; }
            let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
            let pos = POINT { x, y };
            let size = SIZE { cx: w as i32, cy: h as i32 };
            let src = POINT { x: 0, y: 0 };
            let _ = UpdateLayeredWindow(self.hwnd, None, Some(&pos), Some(&size), Some(self.dc), Some(&src), COLORREF(0), Some(&blend), ULW_ALPHA);
        }
    }
}

impl Drop for Layered {
    fn drop(&mut self) { self.free_dib(); }
}

/// Drawing surface. With a mirror width set (right-to-left layouts), every x coordinate
/// is flipped and left/right text alignment swaps, so one layout serves both directions.
/// Glyphs and photos are never flipped, only their positions.
pub struct Canvas<'a> { pub rt: &'a ID2D1RenderTarget, brush: &'a ID2D1SolidColorBrush, mirror: std::cell::Cell<f32> }

impl<'a> Canvas<'a> {
    pub fn new(rt: &'a ID2D1RenderTarget, brush: &'a ID2D1SolidColorBrush) -> Self { Canvas { rt, brush, mirror: std::cell::Cell::new(0.0) } }
}

impl<'a> Canvas<'a> {
    fn use_color(&self, c: Rgb, a: f32) -> &ID2D1SolidColorBrush {
        unsafe { self.brush.SetColor(&color(c, a)); }
        self.brush
    }

    /// Mirror the layout around a surface of width w (0 turns mirroring off).
    pub fn set_mirror(&self, w: f32) { self.mirror.set(w); }
    pub fn mirror(&self) -> f32 { self.mirror.get() }
    /// A layout rectangle in surface coordinates.
    pub fn mx(&self, r: R) -> R { let m = self.mirror.get(); if m > 0.0 { R::new(m - r.x - r.w, r.y, r.w, r.h) } else { r } }
    fn x(&self, x: f32) -> f32 { let m = self.mirror.get(); if m > 0.0 { m - x } else { x } }

    pub fn clear(&self, c: Rgb) { unsafe { self.rt.Clear(Some(&color(c, 1.0))); } }

    pub fn fill(&self, r: R, c: Rgb) { self.fill_a(r, c, 1.0) }
    pub fn fill_a(&self, r: R, c: Rgb, a: f32) {
        let b = self.use_color(c, a);
        unsafe { self.rt.FillRectangle(&self.mx(r).d2d(), b); }
    }

    pub fn stroke(&self, r: R, c: Rgb, width: f32) {
        let b = self.use_color(c, 1.0);
        unsafe { self.rt.DrawRectangle(&self.mx(r).inset(width / 2.0).d2d(), b, width, None); }
    }

    pub fn round_fill(&self, r: R, radius: f32, c: Rgb) { self.round_fill_a(r, radius, c, 1.0) }
    pub fn round_fill_a(&self, r: R, radius: f32, c: Rgb, a: f32) {
        let b = self.use_color(c, a);
        let rr = D2D1_ROUNDED_RECT { rect: self.mx(r).d2d(), radiusX: radius, radiusY: radius };
        unsafe { self.rt.FillRoundedRectangle(&rr, b); }
    }
    pub fn round_stroke(&self, r: R, radius: f32, c: Rgb, width: f32) {
        let b = self.use_color(c, 1.0);
        let rr = D2D1_ROUNDED_RECT { rect: self.mx(r).inset(width / 2.0).d2d(), radiusX: radius, radiusY: radius };
        unsafe { self.rt.DrawRoundedRectangle(&rr, b, width, None); }
    }

    pub fn hline(&self, x0: f32, x1: f32, y: f32, c: Rgb) { self.line(x0, y, x1, y, c, 1.0) }

    pub fn line(&self, x0: f32, y0: f32, x1: f32, y1: f32, c: Rgb, width: f32) {
        let b = self.use_color(c, 1.0);
        unsafe { self.rt.DrawLine(Vector2 { X: self.x(x0), Y: y0 }, Vector2 { X: self.x(x1), Y: y1 }, b, width, None); }
    }

    pub fn circle(&self, cx: f32, cy: f32, r: f32, c: Rgb, width: f32) {
        let b = self.use_color(c, 1.0);
        let e = D2D1_ELLIPSE { point: Vector2 { X: self.x(cx), Y: cy }, radiusX: r, radiusY: r };
        unsafe { self.rt.DrawEllipse(&e, b, width, None); }
    }

    pub fn disc(&self, cx: f32, cy: f32, r: f32, c: Rgb) {
        let b = self.use_color(c, 1.0);
        let e = D2D1_ELLIPSE { point: Vector2 { X: self.x(cx), Y: cy }, radiusX: r, radiusY: r };
        unsafe { self.rt.FillEllipse(&e, b); }
    }

    /// Khatam (eight-pointed star of two squares) as a closed outline, tips at radius r.
    fn khatam_figure(sink: &ID2D1GeometrySink, cx: f32, cy: f32, r: f32) {
        let inner = r * 0.765_367; // cos 45 / cos 22.5: where the two squares cross
        unsafe {
            for i in 0..16 {
                let a = i as f32 * std::f32::consts::PI / 8.0 - std::f32::consts::FRAC_PI_2;
                let rad = if i % 2 == 0 { r } else { inner };
                let p = Vector2 { X: cx + rad * a.cos(), Y: cy + rad * a.sin() };
                if i == 0 { sink.BeginFigure(p, D2D1_FIGURE_BEGIN_HOLLOW); } else { sink.AddLine(p); }
            }
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        }
    }

    /// Zellige star-and-cross field: khatam stars on a square lattice whose axis tips
    /// touch, leaving the classic cross between them. One cached geometry per field.
    pub fn zellige(&self, r: R, cell: f32, c: Rgb, a: f32, width: f32) {
        let r = self.mx(r);
        let m = self.mirror.get();
        self.mirror.set(0.0);
        self.zellige_at(r, cell, c, a, width);
        self.mirror.set(m);
    }

    fn zellige_at(&self, r: R, cell: f32, c: Rgb, a: f32, width: f32) {
        thread_local! { static CACHE: RefCell<HashMap<(i32, i32, i32, i32, i32), ID2D1PathGeometry>> = RefCell::new(HashMap::new()); }
        let key = (r.x as i32, r.y as i32, r.w as i32, r.h as i32, cell as i32);
        let geo = CACHE.with(|m| {
            if let Some(g) = m.borrow().get(&key) { return Some(g.clone()); }
            let geo = with_gfx(|g| unsafe {
                let geo = g.d2d.CreatePathGeometry().ok()?;
                let sink = geo.Open().ok()?;
                let cols = (r.w / cell).ceil() as i32 + 1;
                let rows = (r.h / cell).ceil() as i32 + 1;
                for j in 0..=rows {
                    for i in 0..=cols {
                        Self::khatam_figure(&sink, r.x + i as f32 * cell, r.y + j as f32 * cell, cell * 0.5);
                    }
                }
                sink.Close().ok()?;
                Some(geo)
            })?;
            let mut m = m.borrow_mut();
            if m.len() > 16 { m.clear(); }
            m.insert(key, geo.clone());
            Some(geo)
        });
        if let Some(geo) = geo {
            let b = self.use_color(c, a);
            self.clip(r);
            unsafe { self.rt.DrawGeometry(&geo, b, width, None); }
            self.unclip();
        }
    }

    /// Shift everything drawn after this call down by dy (0 resets). Used for entrance motion.
    pub fn offset_y(&self, dy: f32) {
        let m = windows_numerics::Matrix3x2::translation(0.0, dy);
        unsafe { self.rt.SetTransform(&m); }
    }

    /// Draw what follows at opacity a, as one layer, until pop_fade. Keep the returned
    /// layer alive until then.
    pub fn push_fade(&self, a: f32) -> Option<ID2D1Layer> {
        unsafe {
            let layer = self.rt.CreateLayer(None).ok()?;
            let p = D2D1_LAYER_PARAMETERS {
                contentBounds: D2D_RECT_F { left: -1.0e6, top: -1.0e6, right: 1.0e6, bottom: 1.0e6 },
                geometricMask: std::mem::ManuallyDrop::new(None),
                maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                maskTransform: windows_numerics::Matrix3x2::identity(),
                opacity: a.clamp(0.0, 1.0),
                opacityBrush: std::mem::ManuallyDrop::new(None),
                layerOptions: D2D1_LAYER_OPTIONS_NONE,
            };
            self.rt.PushLayer(&p, &layer);
            Some(layer)
        }
    }
    pub fn pop_fade(&self) { unsafe { self.rt.PopLayer(); } }

    /// A closed outline through the points, with mitred corners.
    pub fn outline(&self, pts: &[(f32, f32)], c: Rgb, a: f32, width: f32) {
        if pts.len() < 3 { return; }
        let b = self.use_color(c, a);
        with_gfx(|g| unsafe {
            if let Ok(geo) = g.d2d.CreatePathGeometry() {
                if let Ok(sink) = geo.Open() {
                    sink.BeginFigure(Vector2 { X: self.x(pts[0].0), Y: pts[0].1 }, D2D1_FIGURE_BEGIN_HOLLOW);
                    for p in &pts[1..] { sink.AddLine(Vector2 { X: self.x(p.0), Y: p.1 }); }
                    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                    let _ = sink.Close();
                    self.rt.DrawGeometry(&geo, b, width, None);
                }
            }
        });
    }

    pub fn polyline(&self, pts: &[(f32, f32)], c: Rgb, a: f32, width: f32) {
        if pts.len() < 2 { return; }
        let b = self.use_color(c, a);
        with_gfx(|g| unsafe {
            if let Ok(geo) = g.d2d.CreatePathGeometry() {
                if let Ok(sink) = geo.Open() {
                    sink.BeginFigure(Vector2 { X: self.x(pts[0].0), Y: pts[0].1 }, D2D1_FIGURE_BEGIN_HOLLOW);
                    for p in &pts[1..] { sink.AddLine(Vector2 { X: self.x(p.0), Y: p.1 }); }
                    sink.EndFigure(D2D1_FIGURE_END_OPEN);
                    let _ = sink.Close();
                    self.rt.DrawGeometry(&geo, b, width, None);
                }
            }
        });
    }

    pub fn disc_a(&self, cx: f32, cy: f32, r: f32, c: Rgb, a: f32) {
        let b = self.use_color(c, a);
        let e = D2D1_ELLIPSE { point: Vector2 { X: self.x(cx), Y: cy }, radiusX: r, radiusY: r };
        unsafe { self.rt.FillEllipse(&e, b); }
    }

    /// Draw a JPEG/PNG scaled to cover `r`. Decoded once per render target and cached.
    pub fn photo(&self, path: &std::path::Path, r: R, alpha: f32) -> bool {
        thread_local! { static CACHE: RefCell<HashMap<(usize, std::path::PathBuf), ID2D1Bitmap>> = RefCell::new(HashMap::new()); }
        let key = (self.rt.as_raw() as usize, path.to_path_buf());
        let bmp = CACHE.with(|m| {
            if let Some(b) = m.borrow().get(&key) { return Some(b.clone()); }
            let b = unsafe { load_bitmap(self.rt, path) }?;
            let mut m = m.borrow_mut();
            if m.len() > 24 { m.clear(); }
            m.insert(key.clone(), b.clone());
            Some(b)
        });
        let Some(bmp) = bmp else { return false };
        let r = self.mx(r);
        unsafe {
            let s = bmp.GetSize();
            let scale = (r.w / s.width).max(r.h / s.height);
            let (sw, sh) = (r.w / scale, r.h / scale);
            let src = D2D_RECT_F { left: (s.width - sw) / 2.0, top: (s.height - sh) / 2.0, right: (s.width + sw) / 2.0, bottom: (s.height + sh) / 2.0 };
            self.rt.DrawBitmap(&bmp, Some(&r.d2d()), alpha, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, Some(&src));
        }
        true
    }

    pub fn text_family(&self, s: &str, r: R, family: &str, size: f32, rtl: bool, c: Rgb) {
        let Some(fmt) = with_gfx(|g| g.format_family(family, size, rtl, self.mirror.get() > 0.0)) else { return };
        let wide: Vec<u16> = s.encode_utf16().collect();
        let b = self.use_color(c, 1.0);
        unsafe { self.rt.DrawText(&wide, &fmt, &self.mx(r).d2d(), b, D2D1_DRAW_TEXT_OPTIONS_NONE, DWRITE_MEASURING_MODE_NATURAL); }
    }

    pub fn clip(&self, r: R) { unsafe { self.rt.PushAxisAlignedClip(&self.mx(r).d2d(), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE); } }
    pub fn unclip(&self) { unsafe { self.rt.PopAxisAlignedClip(); } }

    pub fn text(&self, s: &str, r: R, ts: Ts, c: Rgb) { self.text_a(s, r, ts, c, 1.0) }
    pub fn text_a(&self, s: &str, r: R, ts: Ts, c: Rgb, a: f32) {
        if s.is_empty() { return; }
        let mut ts = ts;
        if self.mirror.get() > 0.0 { ts.align = match ts.align { Align::Left => Align::Right, Align::Right => Align::Left, a => a }; }
        let fmt = with_gfx(|g| g.format(&ts));
        let wide: Vec<u16> = s.encode_utf16().collect();
        let b = self.use_color(c, a);
        unsafe { self.rt.DrawText(&wide, &fmt, &self.mx(r).d2d(), b, D2D1_DRAW_TEXT_OPTIONS_NONE, DWRITE_MEASURING_MODE_NATURAL); }
    }
}

/// Blend two colours: t = 0 gives a, t = 1 gives b.
pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let ch = |s: u32| { let (x, y) = (((a >> s) & 0xFF) as f32, ((b >> s) & 0xFF) as f32); ((x + (y - x) * t).round() as u32) << s };
    ch(16) | ch(8) | ch(0)
}

unsafe fn load_bitmap(rt: &ID2D1RenderTarget, path: &std::path::Path) -> Option<ID2D1Bitmap> {
    use windows::Win32::Graphics::Imaging::*;
    use windows::Win32::System::Com::*;
    let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()?;
    let dec = wic.CreateDecoderFromFilename(&HSTRING::from(path.to_string_lossy().as_ref()), None, windows::Win32::Foundation::GENERIC_READ, WICDecodeMetadataCacheOnDemand).ok()?;
    let frame = dec.GetFrame(0).ok()?;
    let conv = wic.CreateFormatConverter().ok()?;
    conv.Initialize(&frame, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeMedianCut).ok()?;
    rt.CreateBitmapFromWicBitmap(&conv, None).ok()
}

// Keep `Interface` in scope for COM casts used by callers.
#[allow(dead_code)]
fn _iface<T: Interface>() {}
