using System.Globalization;
using System.IO;
using System.Windows;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using Ibada.Core.Models;
using Ibada.Core.Services;
using Windows.Storage;
using Windows.System.UserProfile;

namespace Ibada.App.Services;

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

        var bmp = RenderLockScreenBitmap(
            width: 1920,
            height: 1200,
            today: today,
            snapshot: snapshot,
            location: location,
            placement: placement,
            lang: lang);

        SavePng(bmp, _activeOutputPath);

        try
        {
            var storageFile = await StorageFile.GetFileFromPathAsync(_activeOutputPath);
            await LockScreen.SetImageFileAsync(storageFile);
            return (true, _activeOutputPath, "Windows 11 Lock Screen updated with live Salat schedule.");
        }
        catch (Exception ex)
        {
            return (false, _activeOutputPath, $"Rendered Lock Screen card ({ex.Message}).");
        }
    }

    public async Task<bool> RestoreOriginalLockScreenAsync()
    {
        if (!File.Exists(_backupWallpaperPath))
            return false;

        try
        {
            var storageFile = await StorageFile.GetFileFromPathAsync(_backupWallpaperPath);
            await LockScreen.SetImageFileAsync(storageFile);
            return true;
        }
        catch
        {
            return false;
        }
    }

    public BitmapSource RenderPreviewBitmap(
        DailyPrayerSchedule today,
        PrayerCountdownSnapshot snapshot,
        LocationProfile location,
        LockScreenPlacement placement,
        string lang,
        bool includeSimulatedWindowsClock = true)
    {
        return RenderLockScreenBitmap(
            width: 960,
            height: 600,
            today: today,
            snapshot: snapshot,
            location: location,
            placement: placement,
            lang: lang,
            drawSimulatedClock: includeSimulatedWindowsClock);
    }

    private async Task EnsureOriginalBackupCapturedAsync()
    {
        if (File.Exists(_backupWallpaperPath))
            return;

        try
        {
            using var winrtStream = LockScreen.GetImageStream();
            if (winrtStream is not null && winrtStream.Size > 0)
            {
                using var netStream = winrtStream.AsStreamForRead();
                using var fs = File.Create(_backupWallpaperPath);
                await netStream.CopyToAsync(fs);
            }
        }
        catch
        {
            // Windows Spotlight may restrict reading raw stream; architectural Zellige backdrop is used safely
        }
    }

    private RenderTargetBitmap RenderLockScreenBitmap(
        int width,
        int height,
        DailyPrayerSchedule today,
        PrayerCountdownSnapshot snapshot,
        LocationProfile location,
        LockScreenPlacement placement,
        string lang,
        bool drawSimulatedClock = false)
    {
        double scale = width / 1920.0;
        var visual = new DrawingVisual();

        using (DrawingContext dc = visual.RenderOpen())
        {
            DrawBackdrop(dc, width, height, scale);

            if (drawSimulatedClock)
            {
                // Subtle simulated Windows 11 Lock Screen Clock in preview mode only
                var clockText = CreateText(
                    DateTime.Now.ToString("HH:mm", CultureInfo.InvariantCulture),
                    92 * scale,
                    FontWeights.SemiBold,
                    new SolidColorBrush(Color.FromArgb(225, 248, 250, 252)),
                    "Segoe UI Variable Display, Segoe UI");
                dc.DrawText(clockText, new Point((width - clockText.Width) / 2.0, 96 * scale));

                var subDate = CreateText(
                    today.Date.ToDateTime(TimeOnly.MinValue).ToString("dddd, d MMMM yyyy", CultureInfo.InvariantCulture),
                    21 * scale,
                    FontWeights.Medium,
                    new SolidColorBrush(Color.FromArgb(190, 226, 232, 240)),
                    "Segoe UI Variable Text, Segoe UI");
                dc.DrawText(subDate, new Point((width - subDate.Width) / 2.0, 204 * scale));
            }

            // Salaat First Lock Screen Double-Bezel Card
            double cardW = 760 * scale;
            double cardH = 216 * scale;
            double margin = 56 * scale;

            double cardX = placement == LockScreenPlacement.BottomCenter
                ? (width - cardW) / 2.0
                : width - cardW - margin;
            double cardY = height - cardH - margin;

            // Outer Double-Bezel Shell
            var outerRect = new Rect(cardX - 6 * scale, cardY - 6 * scale, cardW + 12 * scale, cardH + 12 * scale);
            dc.DrawRoundedRectangle(
                new SolidColorBrush(Color.FromArgb(110, 9, 12, 16)),
                new Pen(new SolidColorBrush(Color.FromArgb(65, 212, 168, 83)), 1.2 * scale),
                outerRect,
                28 * scale,
                28 * scale);

            // Inner Core Glass Surface
            var innerRect = new Rect(cardX, cardY, cardW, cardH);
            var cardFill = new LinearGradientBrush(
                Color.FromArgb(236, 13, 18, 24),
                Color.FromArgb(244, 9, 13, 18),
                new Point(0, 0),
                new Point(0, 1));
            dc.DrawRoundedRectangle(
                cardFill,
                new Pen(new SolidColorBrush(Color.FromArgb(48, 255, 255, 255)), 1.0 * scale),
                innerRect,
                22 * scale,
                22 * scale);

            // Header Row: City + Hijri Date + Next Salat Pill
            string cityLabel = $"{LocalizationService.CityDisplay(location, lang)}  ·  {(LocalizationService.IsRtl(lang) ? today.Hijri.FormatArabic() : today.Hijri.FormatLatin())}";
            var headerText = CreateText(
                $"۞  {cityLabel}",
                16.5 * scale,
                FontWeights.SemiBold,
                new SolidColorBrush(Color.FromRgb(212, 168, 83)),
                "Segoe UI Variable Text, Segoe UI");
            dc.DrawText(headerText, new Point(cardX + 26 * scale, cardY + 22 * scale));

            string nextSummary = $"{LocalizationService.Get("NextPrayer", lang)}: {LocalizationService.PrayerName(snapshot.NextPrayer, lang)} {snapshot.NextPrayerTime:HH:mm}";
            var nextBadgeText = CreateText(
                nextSummary,
                14.5 * scale,
                FontWeights.Bold,
                new SolidColorBrush(Color.FromRgb(52, 211, 153)),
                "Segoe UI Variable Text, Segoe UI");

            var pillRect = new Rect(
                cardX + cardW - nextBadgeText.Width - 52 * scale,
                cardY + 18 * scale,
                nextBadgeText.Width + 28 * scale,
                30 * scale);
            dc.DrawRoundedRectangle(
                new SolidColorBrush(Color.FromArgb(38, 16, 185, 129)),
                new Pen(new SolidColorBrush(Color.FromArgb(115, 16, 185, 129)), 1.0 * scale),
                pillRect,
                15 * scale,
                15 * scale);
            dc.DrawText(nextBadgeText, new Point(pillRect.X + 14 * scale, pillRect.Y + 5 * scale));

            // Hairline divider
            dc.DrawLine(
                new Pen(new SolidColorBrush(Color.FromArgb(32, 255, 255, 255)), 1.0 * scale),
                new Point(cardX + 24 * scale, cardY + 64 * scale),
                new Point(cardX + cardW - 24 * scale, cardY + 64 * scale));

            // 6-Column Salat Row (Fajr, Chorouq, Dhuhr, Asr, Maghrib, Isha)
            PrayerKind[] cols = [PrayerKind.Fajr, PrayerKind.Chorouq, PrayerKind.Dhuhr, PrayerKind.Asr, PrayerKind.Maghrib, PrayerKind.Isha];
            double gridLeft = cardX + 20 * scale;
            double gridWidth = cardW - 40 * scale;
            double colW = gridWidth / 6.0;

            for (int i = 0; i < cols.Length; i++)
            {
                var kind = cols[i];
                bool isNext = kind == snapshot.NextPrayer;
                double cx = gridLeft + i * colW;
                var slotRect = new Rect(cx + 4 * scale, cardY + 78 * scale, colW - 8 * scale, 116 * scale);

                if (isNext)
                {
                    var activeGrad = new LinearGradientBrush(
                        Color.FromArgb(64, 16, 185, 129),
                        Color.FromArgb(24, 16, 185, 129),
                        new Point(0, 0),
                        new Point(0, 1));
                    dc.DrawRoundedRectangle(
                        activeGrad,
                        new Pen(new SolidColorBrush(Color.FromArgb(170, 52, 211, 153)), 1.4 * scale),
                        slotRect,
                        16 * scale,
                        16 * scale);
                }
                else
                {
                    dc.DrawRoundedRectangle(
                        new SolidColorBrush(Color.FromArgb(16, 255, 255, 255)),
                        new Pen(new SolidColorBrush(Color.FromArgb(22, 255, 255, 255)), 1.0 * scale),
                        slotRect,
                        14 * scale,
                        14 * scale);
                }

                var nameTxt = CreateText(
                    LocalizationService.PrayerName(kind, lang),
                    14.5 * scale,
                    isNext ? FontWeights.Bold : FontWeights.Medium,
                    new SolidColorBrush(isNext ? Color.FromRgb(110, 231, 183) : Color.FromRgb(148, 163, 184)),
                    "Segoe UI Variable Text, Segoe UI");
                dc.DrawText(nameTxt, new Point(slotRect.X + (slotRect.Width - nameTxt.Width) / 2.0, slotRect.Y + 22 * scale));

                var timeTxt = CreateText(
                    today.GetTime(kind).ToString("HH:mm", CultureInfo.InvariantCulture),
                    22 * scale,
                    FontWeights.Bold,
                    new SolidColorBrush(isNext ? Colors.White : Color.FromRgb(241, 245, 249)),
                    "Cascadia Mono, Consolas, Segoe UI");
                dc.DrawText(timeTxt, new Point(slotRect.X + (slotRect.Width - timeTxt.Width) / 2.0, slotRect.Y + 58 * scale));
            }
        }

        var rtb = new RenderTargetBitmap(width, height, 96, 96, PixelFormats.Pbgra32);
        rtb.Render(visual);
        rtb.Freeze();
        return rtb;
    }

    private void DrawBackdrop(DrawingContext dc, int width, int height, double scale)
    {
        string? baseImgPath = File.Exists(_customBackdropPath)
            ? _customBackdropPath
            : (File.Exists(_backupWallpaperPath) ? _backupWallpaperPath : null);

        if (baseImgPath is not null)
        {
            try
            {
                var bi = new BitmapImage();
                bi.BeginInit();
                bi.CacheOption = BitmapCacheOption.OnLoad;
                bi.UriSource = new Uri(baseImgPath, UriKind.Absolute);
                bi.EndInit();
                bi.Freeze();

                // UniformToFill crop
                double ratio = Math.Max((double)width / bi.PixelWidth, (double)height / bi.PixelHeight);
                double dw = bi.PixelWidth * ratio;
                double dh = bi.PixelHeight * ratio;
                dc.DrawImage(bi, new Rect((width - dw) / 2.0, (height - dh) / 2.0, dw, dh));
                return;
            }
            catch
            {
                // Fall back to architectural Zellige canvas
            }
        }

        // Architectural Moroccan Zellige Obsidian Dusk Backdrop
        var sky = new LinearGradientBrush(
            Color.FromRgb(8, 13, 20),
            Color.FromRgb(14, 24, 32),
            new Point(0.2, 0.0),
            new Point(0.8, 1.0));
        dc.DrawRectangle(sky, null, new Rect(0, 0, width, height));

        // Ambient emerald & Sahara gold glow orbs
        var emeraldOrb = new RadialGradientBrush(
            Color.FromArgb(46, 16, 185, 129),
            Color.FromArgb(0, 16, 185, 129))
        {
            Center = new Point(0.78, 0.25),
            GradientOrigin = new Point(0.78, 0.25),
            RadiusX = 0.45,
            RadiusY = 0.45
        };
        dc.DrawRectangle(emeraldOrb, null, new Rect(0, 0, width, height));

        var goldOrb = new RadialGradientBrush(
            Color.FromArgb(36, 212, 168, 83),
            Color.FromArgb(0, 212, 168, 83))
        {
            Center = new Point(0.18, 0.80),
            GradientOrigin = new Point(0.18, 0.80),
            RadiusX = 0.42,
            RadiusY = 0.42
        };
        dc.DrawRectangle(goldOrb, null, new Rect(0, 0, width, height));

        // Subtle geometric Zellige Rub el Hizb rings
        var ringPen = new Pen(new SolidColorBrush(Color.FromArgb(18, 212, 168, 83)), 1.2 * scale);
        Point center = new(width * 0.5, height * 0.46);
        dc.DrawEllipse(null, ringPen, center, 320 * scale, 320 * scale);
        dc.DrawEllipse(null, ringPen, center, 240 * scale, 240 * scale);
    }

    private static FormattedText CreateText(string text, double size, FontWeight weight, Brush brush, string fontFamily)
    {
        return new FormattedText(
            text,
            CultureInfo.InvariantCulture,
            FlowDirection.LeftToRight,
            new Typeface(new FontFamily(fontFamily), FontStyles.Normal, weight, FontStretches.Normal),
            size,
            brush,
            1.0);
    }

    private static void SavePng(BitmapSource bitmap, string filePath)
    {
        var encoder = new PngBitmapEncoder();
        encoder.Frames.Add(BitmapFrame.Create(bitmap));
        using var fs = File.Create(filePath);
        encoder.Save(fs);
    }
}
