using System.Windows;
using System.Windows.Media;
using Ibada.Core.Models;
using Wpf.Ui.Appearance;

namespace Ibada.App.Services;

/// <summary>
/// Applies the WPF-UI Fluent theme (Mica / system accent) and mirrors the Windows 11 design tokens
/// into the app's brush keys so every surface follows the OS look.
/// </summary>
public static class ThemePaletteManager
{
    public static bool IsDark { get; private set; } = true;

    public static void ApplyTheme(AppThemeKind theme)
    {
        var res = Application.Current?.Resources;
        if (res is null) return;

        IsDark = theme != AppThemeKind.FesAlabaster;
        ApplicationThemeManager.Apply(IsDark ? ApplicationTheme.Dark : ApplicationTheme.Light);

        Color sys;
        try { sys = ApplicationAccentColorManager.SystemAccent; }
        catch { sys = Color.FromRgb(0x00, 0x78, 0xD4); }

        // Dark theme needs a lighter accent for text/highlights, light theme a deeper one.
        Color accentText = IsDark ? Blend(sys, Colors.White, 0.38) : Blend(sys, Colors.Black, 0.22);
        Color onAccent = Luminance(sys) > 0.6 ? Colors.Black : Colors.White;

        if (IsDark)
        {
            Set(res, "InnerCardBrush", "#0DFFFFFF");
            Set(res, "InnerCardElevatedBrush", "#14FFFFFF");
            Set(res, "InnerCardBorderBrush", "#14FFFFFF");
            Set(res, "SubtleSurfaceBrush", "#0FFFFFFF");
            Set(res, "PrimaryTextBrush", "#FFFFFFFF");
            Set(res, "SecondaryTextBrush", "#C5FFFFFF");
            Set(res, "MutedTextBrush", "#8BFFFFFF");
            Set(res, "AccentGoldBrush", "#C5FFFFFF");
            Set(res, "AccentGoldSoftBrush", "#0FFFFFFF");
        }
        else
        {
            Set(res, "InnerCardBrush", "#B3FFFFFF");
            Set(res, "InnerCardElevatedBrush", "#FFFFFFFF");
            Set(res, "InnerCardBorderBrush", "#0F000000");
            Set(res, "SubtleSurfaceBrush", "#80FFFFFF");
            Set(res, "PrimaryTextBrush", "#E4000000");
            Set(res, "SecondaryTextBrush", "#9E000000");
            Set(res, "MutedTextBrush", "#72000000");
            Set(res, "AccentGoldBrush", "#9E000000");
            Set(res, "AccentGoldSoftBrush", "#0A000000");
        }

        SetColor(res, "AccentEmeraldBrush", sys);
        SetColor(res, "AccentEmeraldBrightBrush", accentText);
        SetColor(res, "AccentEmeraldSoftBrush", Color.FromArgb(0x2B, sys.R, sys.G, sys.B));
        SetColor(res, "AccentOnBrush", onAccent);
    }

    private static void Set(ResourceDictionary res, string key, string hex) =>
        SetColor(res, key, (Color)ColorConverter.ConvertFromString(hex));

    private static void SetColor(ResourceDictionary res, string key, Color color)
    {
        var brush = new SolidColorBrush(color);
        brush.Freeze();
        res[key] = brush;
    }

    private static Color Blend(Color a, Color b, double t) => Color.FromRgb(
        (byte)(a.R + (b.R - a.R) * t),
        (byte)(a.G + (b.G - a.G) * t),
        (byte)(a.B + (b.B - a.B) * t));

    private static double Luminance(Color c) => (0.2126 * c.R + 0.7152 * c.G + 0.0722 * c.B) / 255.0;
}
