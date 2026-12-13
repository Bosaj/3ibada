//! Lock screen card. Windows has no API for lock-screen widgets, so the card is drawn
//! onto the user's own lock-screen image and set back through WinRT. The original image
//! is saved first and can be restored. The card sits mid-screen at the side, away from
//! the Windows 11 weather widget (bottom-left), status icons (bottom-right) and the clock
//! and notification stack (top and centre).
use crate::countdown::Snapshot;
use crate::gfx::*;
use crate::i18n::{self, K};
use crate::model::*;
use crate::time::fmt_hm;
use crate::settings;
use std::path::PathBuf;
use std::sync::Mutex;
use windows::core::{Interface, HSTRING};
use windows_numerics::Matrix3x2;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::*;
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};
use windows::Storage::Streams::DataReader;
use windows::Storage::StorageFile;
use windows::System::UserProfile::LockScreen;

pub struct Job { pub day: Day, pub snap: Snapshot, pub city: String, pub lang: Lang, pub hour24: bool, pub place: LockPlace, pub base: Option<PathBuf> }

pub static MESSAGE: Mutex<String> = Mutex::new(String::new());

fn dir() -> PathBuf { let d = settings::data_dir().join("lock"); let _ = std::fs::create_dir_all(&d); d }

fn original_path() -> Option<PathBuf> {
    ["jpg", "png"].iter().map(|e| dir().join(format!("original.{e}"))).find(|p| p.exists())
}

fn err<E: std::fmt::Debug>(what: &str) -> impl Fn(E) -> String + '_ { move |e| format!("{what}: {e:?}") }

/// Save the image Windows currently shows on the lock screen, once.
fn ensure_backup() -> Result<PathBuf, String> {
    if let Some(p) = original_path() { return Ok(p); }
    // Version 1 saved the untouched image here before it ever drew on it.
    let legacy = settings::data_dir().join("lockscreen_original_backup.png");
    if legacy.exists() {
        let p = dir().join("original.png");
        std::fs::copy(&legacy, &p).map_err(err("copy"))?;
        return Ok(p);
    }
    let stream = LockScreen::GetImageStream().map_err(err("GetImageStream"))?;
    let size = stream.Size().map_err(err("Size"))? as u32;
    let reader = DataReader::CreateDataReader(&stream.GetInputStreamAt(0).map_err(err("InputStream"))?).map_err(err("Reader"))?;
    reader.LoadAsync(size).map_err(err("Load"))?.join().map_err(err("Load"))?;
    let mut buf = vec![0u8; size as usize];
    reader.ReadBytes(&mut buf).map_err(err("Read"))?;
    // Never keep our own card as the "original".
    if std::fs::read(dir().join("live.png")).map(|b| b == buf).unwrap_or(false) {
        return Err("the lock screen already shows the 3ibada card; pick your picture in Windows Settings first".into());
    }
    let ext = if buf.starts_with(&[0xFF, 0xD8]) { "jpg" } else { "png" };
    let p = dir().join(format!("original.{ext}"));
    std::fs::write(&p, &buf).map_err(err("write"))?;
    Ok(p)
}

fn set_lock_image(path: &std::path::Path) -> Result<(), String> {
    let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(path.to_string_lossy().as_ref())).map_err(err("file"))?.join().map_err(err("file"))?;
    LockScreen::SetImageFileAsync(&file).map_err(err("set"))?.join().map_err(err("set"))?;
    Ok(())
}

pub fn restore() -> Result<(), String> {
    unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
    let p = original_path().ok_or_else(|| "no backup yet".to_string())?;
    set_lock_image(&p)
}

pub fn apply(job: &Job) -> Result<(), String> {
    unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
    // Back up the original first, even when a chosen picture is used as the base.
    let original = ensure_backup()?;
    let base = match &job.base { Some(p) if p.exists() => p.clone(), _ => original };
    let (w, h) = unsafe { (GetSystemMetrics(SM_CXSCREEN).max(1280) as u32, GetSystemMetrics(SM_CYSCREEN).max(720) as u32) };
    let out = dir().join("live.png");
    render(job, &base, w, h, &out)?;
    set_lock_image(&out)
}

fn render(job: &Job, base: &std::path::Path, w: u32, h: u32, out: &std::path::Path) -> Result<(), String> {
    unsafe {
        let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).map_err(err("wic"))?;
        let target = wic.CreateBitmap(w, h, &GUID_WICPixelFormat32bppPBGRA, WICBitmapCacheOnDemand).map_err(err("bitmap"))?;
        let props = D2D1_RENDER_TARGET_PROPERTIES {
            r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
            pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
            dpiX: 96.0, dpiY: 96.0, usage: D2D1_RENDER_TARGET_USAGE_NONE, minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
        };
        let rt = with_gfx(|g| g.d2d.CreateWicBitmapRenderTarget(&target, &props)).map_err(err("rt"))?;
        let brush = rt.CreateSolidColorBrush(&color(0, 1.0), None).map_err(err("brush"))?;

        // Base image, scaled to cover the screen.
        let decoder = wic.CreateDecoderFromFilename(&HSTRING::from(base.to_string_lossy().as_ref()), None, windows::Win32::Foundation::GENERIC_READ, WICDecodeMetadataCacheOnDemand).map_err(err("decode"))?;
        let frame = decoder.GetFrame(0).map_err(err("frame"))?;
        let conv = wic.CreateFormatConverter().map_err(err("conv"))?;
        conv.Initialize(&frame, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeMedianCut).map_err(err("conv"))?;
        let bmp = rt.CreateBitmapFromWicBitmap(&conv, None).map_err(err("d2dbmp"))?;
        let bs = bmp.GetSize();
        let (fw, fh) = (w as f32, h as f32);
        let scale = (fw / bs.width).max(fh / bs.height);
        let (sw, sh) = (fw / scale, fh / scale);
        let src = D2D_RECT_F { left: (bs.width - sw) / 2.0, top: (bs.height - sh) / 2.0, right: (bs.width + sw) / 2.0, bottom: (bs.height + sh) / 2.0 };
        let dst = D2D_RECT_F { left: 0.0, top: 0.0, right: fw, bottom: fh };

        rt.BeginDraw();
        rt.Clear(Some(&color(0x101114, 1.0)));
        rt.DrawBitmap(&bmp, Some(&dst), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, Some(&src));

        // Card, designed on a 1080p grid and scaled.
        let s = fh / 1080.0;
        let (cw, ch) = (344.0f32, 364.0f32);
        let margin = fw * 0.04;
        let x = match job.place { LockPlace::Right => fw - cw * s - margin, LockPlace::Left => margin };
        let y = (fh - ch * s) / 2.0;
        rt.SetTransform(&Matrix3x2 { M11: s, M12: 0.0, M21: 0.0, M22: s, M31: x, M32: y });
        draw_card(&Canvas::new(&rt, &brush), job, cw, ch);
        rt.SetTransform(&Matrix3x2::identity());
        rt.EndDraw(None, None).map_err(err("draw"))?;

        // Encode to PNG.
        let enc = wic.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null()).map_err(err("enc"))?;
        let stream = wic.CreateStream().map_err(err("stream"))?;
        stream.InitializeFromFilename(&HSTRING::from(out.to_string_lossy().as_ref()), windows::Win32::Foundation::GENERIC_WRITE.0).map_err(err("stream"))?;
        enc.Initialize(&stream, WICBitmapEncoderNoCache).map_err(err("enc"))?;
        let mut frame_out: Option<IWICBitmapFrameEncode> = None;
        enc.CreateNewFrame(&mut frame_out, std::ptr::null_mut()).map_err(err("frame"))?;
        let fe = frame_out.ok_or("no frame")?;
        fe.Initialize(None).map_err(err("frame"))?;
        fe.SetSize(w, h).map_err(err("size"))?;
        let mut fmt = GUID_WICPixelFormat32bppBGRA;
        fe.SetPixelFormat(&mut fmt).map_err(err("fmt"))?;
        fe.WriteSource(&target.cast::<IWICBitmapSource>().map_err(err("cast"))?, std::ptr::null()).map_err(err("write"))?;
        fe.Commit().map_err(err("commit"))?;
        enc.Commit().map_err(err("commit"))?;
    }
    Ok(())
}

fn draw_card(c: &Canvas, j: &Job, w: f32, h: f32) {
    let p = pal(true);
    let rtl = j.lang.is_rtl();
    let panel = R::new(0.0, 0.0, w, h);
    c.fill_a(panel, p.bg, 0.82);
    c.stroke(panel, p.rule, 1.0);
    // Sky band of the current prayer period, with the zellige field.
    let sky = crate::views::SKY[match j.snap.current { Prayer::Fajr => 1, Prayer::Dhuhr => 3, Prayer::Asr => 4, Prayer::Maghrib => 5, _ => 0 }];
    c.fill(R::new(0.0, 0.0, w, 58.0), sky);
    c.zellige(R::new(w * 0.5, 0.0, w * 0.5, 58.0), 30.0, crate::views::BAND_INK, 0.14, 1.0);
    let body = |s: f32| { let t = Ts::new(s).rtl(rtl); t };
    let name_ts = |s: f32| { let t = Ts::new(s).bold().rtl(rtl); if rtl { t } else { t.display() } };

    // Header
    crate::logo::draw_small(c, if rtl { w - 28.0 } else { 28.0 }, 28.0, 24.0, p.now);
    let (hx, hw) = (50.0, w - 100.0);
    let hdr = if rtl { R::new(w - 50.0 - hw, 8.0, hw, 22.0) } else { R::new(hx, 8.0, hw, 22.0) };
    c.text(&j.city, hdr, body(14.0).bold(), p.ink);
    c.text(&j.day.hijri.format(j.lang), if rtl { R::new(w - 50.0 - hw, 28.0, hw, 18.0) } else { R::new(hx, 28.0, hw, 18.0) }, body(11.5), p.muted);
    c.hline(0.0, w, 58.0, p.rule);

    // Hero: next prayer
    let name = i18n::prayer(j.lang, j.snap.next);
    let time = fmt_hm(j.snap.next_minute, j.hour24);
    c.text(&i18n::t(j.lang, K::Next).to_uppercase(), R::new(20.0, 64.0, w - 40.0, 16.0), body(10.0).bold().right_if(rtl), p.muted);
    if rtl {
        c.text(name, R::new(w / 2.0, 82.0, w / 2.0 - 20.0, 44.0), name_ts(30.0).right(), p.ink);
        c.text(&time, R::new(20.0, 82.0, w / 2.0, 44.0), Ts::new(30.0).bold().display(), p.accent);
    } else {
        c.text(name, R::new(20.0, 82.0, w / 2.0, 44.0), name_ts(30.0), p.ink);
        c.text(&time, R::new(w / 2.0, 82.0, w / 2.0 - 20.0, 44.0), Ts::new(30.0).bold().display().right(), p.accent);
    }
    c.hline(0.0, w, 134.0, p.ink);

    // Ledger
    let row = 38.0;
    for (i, pr) in Prayer::ALL.iter().enumerate() {
        let y = 134.0 + i as f32 * row;
        let t = j.day.time(*pr);
        let is_next = j.snap.next == *pr;
        let muted = *pr == Prayer::Chorouq;
        let ink = if muted { p.muted } else { p.ink };
        c.hline(0.0, w, y + row - 0.5, p.rule);
        if is_next { c.fill(if rtl { R::new(w - 3.0, y + 7.0, 3.0, row - 14.0) } else { R::new(0.0, y + 7.0, 3.0, row - 14.0) }, p.now); }
        let label = i18n::prayer(j.lang, *pr);
        let lt = if muted { body(13.0) } else { name_ts(15.0) };
        let tt = Ts::new(16.0).display().medium();
        if rtl {
            c.text(label, R::new(w * 0.45, y, w * 0.55 - 18.0, row), lt.right(), ink);
            c.text(&fmt_hm(t, j.hour24), R::new(18.0, y, w * 0.45, row), tt, ink);
        } else {
            c.text(label, R::new(18.0, y, w * 0.55, row), lt, ink);
            c.text(&fmt_hm(t, j.hour24), R::new(w * 0.45, y, w * 0.55 - 18.0, row), tt.right(), ink);
        }
    }
}

trait RightIf { fn right_if(self, on: bool) -> Self; }
impl RightIf for Ts { fn right_if(self, on: bool) -> Self { if on { self.right() } else { self } } }

/// Run `work` on a worker thread and tell the UI thread when it is done.
pub fn spawn(core: isize, work: impl FnOnce() -> Result<String, String> + Send + 'static) {
    std::thread::spawn(move || {
        let msg = match work() { Ok(m) => m, Err(e) => format!("ERR {e}") };
        let _ = std::fs::write(dir().join("last.txt"), &msg);
        if let Ok(mut g) = MESSAGE.lock() { *g = msg; }
        unsafe {
            let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                Some(windows::Win32::Foundation::HWND(core as *mut _)), crate::app::WM_LOCKDONE,
                windows::Win32::Foundation::WPARAM(0), windows::Win32::Foundation::LPARAM(0));
        }
    });
}
