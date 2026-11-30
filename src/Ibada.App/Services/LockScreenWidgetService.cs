using System.Globalization;
using System.IO;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using Ibada.Core.Models;
using Windows.Storage;
using Windows.System.UserProfile;

namespace Ibada.App.Services;

/// <summary>
/// Composites the prayer schedule onto the user's lock screen wallpaper.
/// Windows draws the clock at top-centre and status icons at the bottom-centre/right, so the schedule lives in the
/// empty left column as plain typography over a soft scrim (no card, nothing covering system UI).
/// Re-rendered only when the next prayer changes (6x/day).
/// </summary>
public sealed class LockScreenWidgetService
{
    private readonly string _dataDir;
    private readonly string _backupWallpaperPath;
    private readonly string _customBackdropPath;
    private readonly string _activeOutputPath;

    public LockScreenWidgetService(string dataDirectory)
    {
        _dataDir = dataDirectory;
        Directory.CreateDirectory(_dataDir);
        _backupWallpaperPath = Path.Combine(_dataDir, "lockscreen_original_backup.png");
        _customBackdropPath = Path.Combine(_dataDir, "lockscreen_custom_base.png");
        _activeOutputPath = Path.Combine(_dataDir, "lockscreen_ibada_live.png");
    }

    public string ActiveImagePath => _activeOutputPath;
    public bool HasOriginalBackup => File.Exists(_backupWallpaperPath);

    [DllImport("user32.dll")]
    private static extern int GetSystemMetrics(int index);

    public void SetCustomBackdropImage(string sourceFilePath)
    {
        if (File.Exists(sourceFilePath))
            File.Copy(sourceFilePath, _customBackdropPath, overwrite: true);
    }

    public async Task<(bool AppliedToSystem, string OutputPath, string StatusMessage)> UpdateLockScreenAsync(
        DailyPrayerSchedule today,
        PrayerCountdownSnapshot snapshot,
        LocationProfile location,
        LockScreenPlacement placement,
        string lang)
    {
        await EnsureOriginalBackupCapturedAsync();

        // Render at the real screen resolution so nothing is rescaled by Windows.
        int w = Math.Max(1280, GetSystemMetrics(0));
        int h = Math.Max(720, GetSystemMetrics(1));
        var bmp = Render(w, h, today, snapshot, location, placement, lang, drawSimulatedSystemUi: false);
        SavePng(bmp, _activeOutputPath);

        try
        {
            var file = await StorageFile.GetFileFromPathAsync(_activeOutputPath);
            await LockScreen.SetImageFileAsync(file);
            return (true, _activeOutputPath, "Lock screen updated.");
        }
        catch (Exception ex)
        {
            return (false, _activeOutputPath, $"Image saved, but Windows refused it ({ex.Message}).");
        }
    }

    public async Task<bool> RestoreOriginalLockScreenAsync()
    {
        if (!File.Exists(_backupWallpaperPath)) return false;
        try
        {
            var file = await StorageFile.GetFileFromPathAsync(_backupWallpaperPath);
            await LockScreen.SetImageFileAsync(file);
            return true;
        }
        catch { return false; }
    }

    public BitmapSource RenderPreviewBitmap(
        DailyPrayerSchedule today,
        PrayerCountdownSnapshot snapshot,
        LocationProfile location,
        LockScreenPlacement placement,
        string lang,
        bool includeSimulatedWindowsClock = true)
    {
        int sw = Math.Max(1280, GetSystemMetrics(0));
        int sh = Math.Max(720, GetSystemMetrics(1));
        int pw = 960;
        int ph = (int)Math.Round(pw * (double)sh / sw);
        return Render(pw, ph, today, snapshot, location, placement, lang, includeSimulatedWindowsClock);
    }

    private async Task EnsureOriginalBackupCapturedAsync()
    {
        if (File.Exists(_backupWallpaperPath)) return;
        try
        {
            using var winrtStream = LockScreen.GetImageStream();
            if (winrtStream is not null && winrtStream.Size > 0)
            {
                using var net = winrtStream.AsStreamForRead();
                using var fs = File.Create(_backupWallpaperPath);
                await net.CopyToAsync(fs);
            }
        }
        catch
        {
            // Spotlight can hide the stream; a neutral dark backdrop is used instead.
        }
    }

    private RenderTargetBitmap Render(
        int width,
        int height,
        DailyPrayerSchedule today,
        PrayerCountdownSnapshot snapshot,
        LocationProfile location,
        LockScreenPlacement placement,
        string lang,
        bool drawSimulatedSystemUi)
    {
        double s = height / 1080.0;
        bool rtl = LocalizationService.IsRtl(lang);
        var visual = new DrawingVisual();

        using (DrawingContext dc = visual.RenderOpen())
        {
            DrawBackdrop(dc, width, height);

            // Scrim only where text sits, fading to nothing.
            bool leftSide = placement != LockScreenPlacement.BottomCenter ? !rtl : false;
            var scrim = new LinearGradientBrush
            {
                StartPoint = new Point(leftSide ? 0 : 1, 0),
                EndPoint = new Point(leftSide ? 1 : 0, 0)
            };
            scrim.GradientStops.Add(new GradientStop(Color.FromArgb(150, 0, 0, 0), 0.0));
            scrim.GradientStops.Add(new GradientStop(Color.FromArgb(70, 0, 0, 0), 0.30));
            scrim.GradientStops.Add(new GradientStop(Color.FromArgb(0, 0, 0, 0), 0.52));
            dc.DrawRectangle(scrim, null, new Rect(0, 0, width, height));

            if (drawSimulatedSystemUi)
                DrawSimulatedSystemUi(dc, width, height, s, today);

            var accent = SystemAccentLight();
            var white = Brushes.White;
            var white70 = new SolidColorBrush(Color.FromArgb(178, 255, 255, 255)); white70.Freeze();
            var white45 = new SolidColorBrush(Color.FromArgb(115, 255, 255, 255)); white45.Freeze();
            var hair = new Pen(new SolidColorBrush(Color.FromArgb(46, 255, 255, 255)), Math.Max(1, s)); hair.Freeze();

            double colW = 400 * s;
            double x = rtl ? width - 96 * s - colW : 96 * s;
            if (placement == LockScreenPlacement.BottomCenter) x = (width - colW) / 2.0;
            double y = height * 0.44;

            string cityLine = $"{LocalizationService.CityDisplay(location, lang)}  ·  {(rtl ? today.Hijri.FormatArabic() : today.Hijri.FormatLatin())}";
            dc.DrawText(Text(cityLine, 17 * s, FontWeights.Normal, white70, "Segoe UI Variable Text, Segoe UI", colW, rtl), new Point(x, y));
            y += 38 * s;

            string nextCaption = $"{LocalizationService.Get("NextPrayer", lang)} · {LocalizationService.PrayerName(snapshot.NextPrayer, lang)}";
            dc.DrawText(Text(nextCaption, 22 * s, FontWeights.SemiBold, white, "Segoe UI Variable Display, Segoe UI", colW, rtl), new Point(x, y));
            y += 34 * s;

            dc.DrawText(Text(snapshot.NextPrayerTime.ToString("HH:mm", CultureInfo.InvariantCulture), 104 * s, FontWeights.Light, white, "Segoe UI Variable Display, Segoe UI", colW, rtl), new Point(x - 4 * s, y - 6 * s));
            y += 118 * s;

            dc.DrawText(Text(LocalizationService.Remaining(snapshot.Remaining, lang), 19 * s, FontWeights.SemiBold, accent, "Segoe UI Variable Text, Segoe UI", colW, rtl), new Point(x, y));
            y += 52 * s;

            PrayerKind[] rows = [PrayerKind.Fajr, PrayerKind.Chorouq, PrayerKind.Dhuhr, PrayerKind.Asr, PrayerKind.Maghrib, PrayerKind.Isha];
            double rowH = 38 * s;
            foreach (var kind in rows)
            {
                bool isNext = kind == snapshot.NextPrayer;
                bool passed = !isNext && today.GetTime(kind) < snapshot.NextPrayerTime && snapshot.NextPrayerDateTime.Date == today.Date.ToDateTime(TimeOnly.MinValue).Date;
                var brush = isNext ? white : (passed ? white45 : white70);
                var weight = isNext ? FontWeights.SemiBold : FontWeights.Normal;

                dc.DrawLine(hair, new Point(x, y), new Point(x + colW, y));

                if (isNext)
                    dc.DrawRoundedRectangle(accent, null, new Rect(rtl ? x + colW - 4 * s : x, y + 8 * s, 4 * s, rowH - 16 * s), 2 * s, 2 * s);

                var name = Text(LocalizationService.PrayerName(kind, lang), 19 * s, weight, brush, "Segoe UI Variable Text, Segoe UI", colW, rtl);
                var time = Text(today.GetTime(kind).ToString("HH:mm", CultureInfo.InvariantCulture), 19 * s, weight, brush, "Segoe UI Variable Text, Segoe UI", colW, false);

                double nameX = rtl ? x + colW - 18 * s - name.Width : x + 18 * s;
                double timeX = rtl ? x + 4 * s : x + colW - time.Width;
                dc.DrawText(name, new Point(nameX, y + (rowH - name.Height) / 2.0));
                dc.DrawText(time, new Point(timeX, y + (rowH - time.Height) / 2.0));
                y += rowH;
            }
            dc.DrawLine(hair, new Point(x, y), new Point(x + colW, y));
        }

        var rtb = new RenderTargetBitmap(width, height, 96, 96, PixelFormats.Pbgra32);
        rtb.Render(visual);
        rtb.Freeze();
        return rtb;
    }

    /// <summary>Preview only: shows where Windows itself draws things so the safe area is obvious.</summary>
    private static void DrawSimulatedSystemUi(DrawingContext dc, int width, int height, double s, DailyPrayerSchedule today)
    {
        var clock = Text(DateTime.Now.ToString("HH:mm", CultureInfo.InvariantCulture), 120 * s, FontWeights.SemiBold,
            new SolidColorBrush(Color.FromArgb(230, 255, 255, 255)), "Segoe UI Variable Display, Segoe UI", width, false);
        dc.DrawText(clock, new Point((width - clock.Width) / 2.0, 80 * s));

        var date = Text(today.Date.ToDateTime(TimeOnly.MinValue).ToString("dddd, d MMMM", CultureInfo.InvariantCulture), 24 * s, FontWeights.Normal,
            new SolidColorBrush(Color.FromArgb(200, 255, 255, 255)), "Segoe UI Variable Text, Segoe UI", width, false);
        dc.DrawText(date, new Point((width - date.Width) / 2.0, 80 * s + clock.Height - 4 * s));

        var pen = new Pen(new SolidColorBrush(Color.FromArgb(150, 255, 255, 255)), 2 * s);
        for (int i = 0; i < 3; i++)
            dc.DrawEllipse(null, pen, new Point(width - (64 + i * 50) * s, height - 52 * s), 11 * s, 11 * s);
    }

    private void DrawBackdrop(DrawingContext dc, int width, int height)
    {
        string? path = File.Exists(_customBackdropPath) ? _customBackdropPath
            : File.Exists(_backupWallpaperPath) ? _backupWallpaperPath : null;

        if (path is not null)
        {
            try
            {
                var bi = new BitmapImage();
                bi.BeginInit();
                bi.CacheOption = BitmapCacheOption.OnLoad;
                bi.UriSource = new Uri(path, UriKind.Absolute);
                bi.EndInit();
                bi.Freeze();

                double ratio = Math.Max((double)width / bi.PixelWidth, (double)height / bi.PixelHeight);
                double dw = bi.PixelWidth * ratio;
                double dh = bi.PixelHeight * ratio;
                dc.DrawImage(bi, new Rect((width - dw) / 2.0, (height - dh) / 2.0, dw, dh));
                return;
            }
            catch { /* fall through to neutral backdrop */ }
        }

        var bg = new LinearGradientBrush(Color.FromRgb(18, 24, 33), Color.FromRgb(34, 46, 60), 35);
        dc.DrawRectangle(bg, null, new Rect(0, 0, width, height));
    }

    private static Brush SystemAccentLight()
    {
        Color c;
        try { c = Wpf.Ui.Appearance.ApplicationAccentColorManager.SystemAccent; }
        catch { c = Color.FromRgb(0x00, 0x78, 0xD4); }
        var light = Color.FromRgb((byte)(c.R + (255 - c.R) * 0.45), (byte)(c.G + (255 - c.G) * 0.45), (byte)(c.B + (255 - c.B) * 0.45));
        var b = new SolidColorBrush(light);
        b.Freeze();
        return b;
    }

    private static FormattedText Text(string text, double size, FontWeight weight, Brush brush, string family, double maxWidth, bool rtl)
    {
        return new FormattedText(
            text,
            CultureInfo.InvariantCulture,
            rtl ? FlowDirection.RightToLeft : FlowDirection.LeftToRight,
            new Typeface(new FontFamily(family), FontStyles.Normal, weight, FontStretches.Normal),
            size,
            brush,
            1.0)
        { MaxTextWidth = Math.Max(10, maxWidth), MaxLineCount = 1, Trimming = TextTrimming.CharacterEllipsis };
    }

    private static void SavePng(BitmapSource bitmap, string filePath)
    {
        var enc = new PngBitmapEncoder();
        enc.Frames.Add(BitmapFrame.Create(bitmap));
        using var fs = File.Create(filePath);
        enc.Save(fs);
    }
}
