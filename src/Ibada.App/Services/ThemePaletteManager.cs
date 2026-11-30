using System.Windows;
using System.Windows.Media;
using Ibada.Core.Models;

namespace Ibada.App.Services;

public static class ThemePaletteManager
{
    public static void ApplyTheme(AppThemeKind theme)
    {
        var res = Application.Current?.Resources;
        if (res is null) return;

        if (theme == AppThemeKind.FesAlabaster)
        {
            SetBrush(res, "AppCanvasBrush", "#F7F4ED");
            SetBrush(res, "OuterBezelBrush", "#EFEAE0");
            SetBrush(res, "OuterBezelBorderBrush", "#DFD7C8");
            SetBrush(res, "InnerCardBrush", "#FCFBF8");
            SetBrush(res, "InnerCardElevatedBrush", "#F2EDE3");
            SetBrush(res, "InnerCardBorderBrush", "#E3DACB");
            SetBrush(res, "SubtleSurfaceBrush", "#EFEAE0");
            SetBrush(res, "PrimaryTextBrush", "#131C18");
            SetBrush(res, "SecondaryTextBrush", "#4B5E56");
            SetBrush(res, "MutedTextBrush", "#7D8E86");
            SetBrush(res, "AccentEmeraldBrush", "#059669");
            SetBrush(res, "AccentEmeraldBrightBrush", "#047857");
            SetBrush(res, "AccentEmeraldSoftBrush", "#1F059669");
            SetBrush(res, "AccentGoldBrush", "#A87624");
            SetBrush(res, "AccentGoldSoftBrush", "#22A87624");
        }
        else
        {
            SetBrush(res, "AppCanvasBrush", "#080B0F");
            SetBrush(res, "OuterBezelBrush", "#0D1218");
            SetBrush(res, "OuterBezelBorderBrush", "#1D2733");
            SetBrush(res, "InnerCardBrush", "#111720");
            SetBrush(res, "InnerCardElevatedBrush", "#161E29");
            SetBrush(res, "InnerCardBorderBrush", "#243140");
            SetBrush(res, "SubtleSurfaceBrush", "#18222E");
            SetBrush(res, "PrimaryTextBrush", "#F4F7FA");
            SetBrush(res, "SecondaryTextBrush", "#94A3B8");
            SetBrush(res, "MutedTextBrush", "#5E7085");
            SetBrush(res, "AccentEmeraldBrush", "#10B981");
            SetBrush(res, "AccentEmeraldBrightBrush", "#34D399");
            SetBrush(res, "AccentEmeraldSoftBrush", "#1E10B981");
            SetBrush(res, "AccentGoldBrush", "#D4A853");
            SetBrush(res, "AccentGoldSoftBrush", "#22D4A853");
        }
    }

    private static void SetBrush(ResourceDictionary res, string key, string hex)
    {
        var color = (Color)ColorConverter.ConvertFromString(hex);
        var brush = new SolidColorBrush(color);
        brush.Freeze();
        res[key] = brush;
    }
}
