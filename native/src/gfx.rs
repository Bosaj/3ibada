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
}

impl Ts {
    pub fn new(size: f32) -> Ts { Ts { size, weight: 400, font: Font::Body, align: Align::Left, rtl: false } }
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
    fn key(&self) -> (u32, i32, Font, Align, bool) { ((self.size * 10.0) as u32, self.weight, self.font, self.align, self.rtl) }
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

pub struct Gfx {
    pub d2d: ID2D1Factory,
    pub dw: IDWriteFactory,
    maghribi: Option<IDWriteFontCollection>,
    formats: HashMap<(u32, i32, Font, Align, bool), IDWriteTextFormat>,
}

thread_local! { static GFX: RefCell<Option<Gfx>> = const { RefCell::new(None) }; }

pub fn with_gfx<R>(f: impl FnOnce(&mut Gfx) -> R) -> R {
    GFX.with(|g| {
        let mut g = g.borrow_mut();
        if g.is_none() {
            let d2d: ID2D1Factory = unsafe { D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None).expect("Direct2D") };
            let dw: IDWriteFactory = unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED).expect("DirectWrite") };
            let maghribi = maghribi_collection(&dw);
            *g = Some(Gfx { d2d, dw, maghribi, formats: HashMap::new() });
        }
        f(g.as_mut().unwrap())
    })
}

impl Gfx {
    fn format(&mut self, ts: &Ts) -> IDWriteTextFormat {
        let key = ts.key();
        if let Some(f) = self.formats.get(&key) { return f.clone(); }
        // Arabic (right-to-left) text uses Aldhabi, the Maghribi-style face shipped with Windows.
        let maghribi = ts.rtl && ts.font != Font::Display;
        let maghribi = maghribi || matches!(ts.font, Font::Arabic | Font::Callig);
        let embedded = maghribi && self.maghribi.is_some();
        let family = if embedded { MAGHRIBI_FAMILY } else if maghribi { "Aldhabi" } else {
            match ts.font { Font::Body => "Segoe UI", Font::Display => "Bahnschrift", Font::Serif => "Sitka Banner", Font::Arabic | Font::Callig => "Aldhabi" }
        };
        let collection = if embedded { self.maghribi.clone() } else { None };
        let size = if maghribi && ts.font == Font::Body { ts.size * 1.42 } else { ts.size };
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
            let _ = fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
            let _ = fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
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
        f(&Canvas { rt: &rt, brush: &brush });
        let r = unsafe { rt.EndDraw(None, None) };
        if let Err(e) = r {
            if e.code().0 as u32 == 0x8899000C { // D2DERR_RECREATE_TARGET
                self.rt = None;
                self.brush = None;
            }
        }
    }
}

pub struct Canvas<'a> { pub rt: &'a ID2D1RenderTarget, brush: &'a ID2D1SolidColorBrush }

impl<'a> Canvas<'a> {
    pub fn new(rt: &'a ID2D1RenderTarget, brush: &'a ID2D1SolidColorBrush) -> Self { Canvas { rt, brush } }
}

impl<'a> Canvas<'a> {
    fn use_color(&self, c: Rgb, a: f32) -> &ID2D1SolidColorBrush {
        unsafe { self.brush.SetColor(&color(c, a)); }
        self.brush
    }

    pub fn clear(&self, c: Rgb) { unsafe { self.rt.Clear(Some(&color(c, 1.0))); } }

    pub fn fill(&self, r: R, c: Rgb) { self.fill_a(r, c, 1.0) }
    pub fn fill_a(&self, r: R, c: Rgb, a: f32) {
        let b = self.use_color(c, a);
        unsafe { self.rt.FillRectangle(&r.d2d(), b); }
    }

    pub fn stroke(&self, r: R, c: Rgb, width: f32) {
        let b = self.use_color(c, 1.0);
        unsafe { self.rt.DrawRectangle(&r.inset(width / 2.0).d2d(), b, width, None); }
    }

    pub fn round_fill(&self, r: R, radius: f32, c: Rgb) {
        let b = self.use_color(c, 1.0);
        let rr = D2D1_ROUNDED_RECT { rect: r.d2d(), radiusX: radius, radiusY: radius };
        unsafe { self.rt.FillRoundedRectangle(&rr, b); }
    }

    pub fn hline(&self, x0: f32, x1: f32, y: f32, c: Rgb) { self.line(x0, y, x1, y, c, 1.0) }

    pub fn line(&self, x0: f32, y0: f32, x1: f32, y1: f32, c: Rgb, width: f32) {
        let b = self.use_color(c, 1.0);
        unsafe { self.rt.DrawLine(Vector2 { X: x0, Y: y0 }, Vector2 { X: x1, Y: y1 }, b, width, None); }
    }

    pub fn circle(&self, cx: f32, cy: f32, r: f32, c: Rgb, width: f32) {
        let b = self.use_color(c, 1.0);
        let e = D2D1_ELLIPSE { point: Vector2 { X: cx, Y: cy }, radiusX: r, radiusY: r };
        unsafe { self.rt.DrawEllipse(&e, b, width, None); }
    }

    pub fn disc(&self, cx: f32, cy: f32, r: f32, c: Rgb) {
        let b = self.use_color(c, 1.0);
        let e = D2D1_ELLIPSE { point: Vector2 { X: cx, Y: cy }, radiusX: r, radiusY: r };
        unsafe { self.rt.FillEllipse(&e, b); }
    }

    /// Eight-pointed star (two overlaid squares): the Rub el Hizb, drawn flat.
    pub fn star8(&self, cx: f32, cy: f32, r: f32, c: Rgb) {
        let pts: Vec<Vector2> = (0..16)
            .map(|i| {
                let a = (i as f32) * std::f32::consts::PI / 8.0 - std::f32::consts::FRAC_PI_2;
                let rad = if i % 2 == 0 { r } else { r * 0.72 };
                Vector2 { X: cx + rad * a.cos(), Y: cy + rad * a.sin() }
            })
            .collect();
        self.polygon(&pts, c);
    }

    pub fn polygon(&self, pts: &[Vector2], c: Rgb) {
        if pts.len() < 3 { return; }
        let b = self.use_color(c, 1.0);
        with_gfx(|g| unsafe {
            if let Ok(geo) = g.d2d.CreatePathGeometry() {
                if let Ok(sink) = geo.Open() {
                    sink.BeginFigure(pts[0], D2D1_FIGURE_BEGIN_FILLED);
                    for p in &pts[1..] { sink.AddLine(*p); }
                    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                    let _ = sink.Close();
                    self.rt.FillGeometry(&geo, b, None);
                }
            }
        });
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

    pub fn khatam_outline(&self, cx: f32, cy: f32, r: f32, c: Rgb, a: f32, width: f32) {
        let b = self.use_color(c, a);
        with_gfx(|g| unsafe {
            if let Ok(geo) = g.d2d.CreatePathGeometry() {
                if let Ok(sink) = geo.Open() {
                    Self::khatam_figure(&sink, cx, cy, r);
                    let _ = sink.Close();
                    self.rt.DrawGeometry(&geo, b, width, None);
                }
            }
        });
    }

    /// Zellige star-and-cross field: khatam stars on a square lattice whose axis tips
    /// touch, leaving the classic cross between them. One cached geometry per field.
    pub fn zellige(&self, r: R, cell: f32, c: Rgb, a: f32, width: f32) {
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

    pub fn polyline(&self, pts: &[(f32, f32)], c: Rgb, a: f32, width: f32) {
        if pts.len() < 2 { return; }
        let b = self.use_color(c, a);
        with_gfx(|g| unsafe {
            if let Ok(geo) = g.d2d.CreatePathGeometry() {
                if let Ok(sink) = geo.Open() {
                    sink.BeginFigure(Vector2 { X: pts[0].0, Y: pts[0].1 }, D2D1_FIGURE_BEGIN_HOLLOW);
                    for p in &pts[1..] { sink.AddLine(Vector2 { X: p.0, Y: p.1 }); }
                    sink.EndFigure(D2D1_FIGURE_END_OPEN);
                    let _ = sink.Close();
                    self.rt.DrawGeometry(&geo, b, width, None);
                }
            }
        });
    }

    pub fn disc_a(&self, cx: f32, cy: f32, r: f32, c: Rgb, a: f32) {
        let b = self.use_color(c, a);
        let e = D2D1_ELLIPSE { point: Vector2 { X: cx, Y: cy }, radiusX: r, radiusY: r };
        unsafe { self.rt.FillEllipse(&e, b); }
    }

    pub fn clip(&self, r: R) { unsafe { self.rt.PushAxisAlignedClip(&r.d2d(), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE); } }
    pub fn unclip(&self) { unsafe { self.rt.PopAxisAlignedClip(); } }

    pub fn text(&self, s: &str, r: R, ts: Ts, c: Rgb) { self.text_a(s, r, ts, c, 1.0) }
    pub fn text_a(&self, s: &str, r: R, ts: Ts, c: Rgb, a: f32) {
        if s.is_empty() { return; }
        let fmt = with_gfx(|g| g.format(&ts));
        let wide: Vec<u16> = s.encode_utf16().collect();
        let b = self.use_color(c, a);
        unsafe { self.rt.DrawText(&wide, &fmt, &r.d2d(), b, D2D1_DRAW_TEXT_OPTIONS_NONE, DWRITE_MEASURING_MODE_NATURAL); }
    }
}

// Keep `Interface` in scope for COM casts used by callers.
#[allow(dead_code)]
fn _iface<T: Interface>() {}
