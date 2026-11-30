using Ibada.Core.Models;

namespace Ibada.App.Services;

public static class LocalizationService
{
    public static bool IsRtl(string lang) => string.Equals(lang, "ar", StringComparison.OrdinalIgnoreCase);

    public static string PrayerName(PrayerKind kind, string lang) => (kind, NormalizeLang(lang)) switch
    {
        (PrayerKind.Fajr, "ar") => "الفجر",
        (PrayerKind.Chorouq, "ar") => "الشروق",
        (PrayerKind.Dhuhr, "ar") => "الظهر",
        (PrayerKind.Asr, "ar") => "العصر",
        (PrayerKind.Maghrib, "ar") => "المغرب",
        (PrayerKind.Isha, "ar") => "العشاء",

        (PrayerKind.Fajr, "fr") => "Al-Fajr",
        (PrayerKind.Chorouq, "fr") => "Chourouk",
        (PrayerKind.Dhuhr, "fr") => "Ad-Dohr",
        (PrayerKind.Asr, "fr") => "Al-Asr",
        (PrayerKind.Maghrib, "fr") => "Al-Maghrib",
        (PrayerKind.Isha, "fr") => "Al-Ichaa",

        (PrayerKind.Fajr, _) => "Fajr",
        (PrayerKind.Chorouq, _) => "Chorouq",
        (PrayerKind.Dhuhr, _) => "Dhuhr",
        (PrayerKind.Asr, _) => "Asr",
        (PrayerKind.Maghrib, _) => "Maghrib",
        (PrayerKind.Isha, _) => "Isha",
        _ => kind.ToString()
    };

    public static string Get(string key, string lang) => (key, NormalizeLang(lang)) switch
    {
        ("NextPrayer", "ar") => "الصلاة القادمة",
        ("NextPrayer", "fr") => "Prochaine prière",
        ("NextPrayer", _) => "Next prayer",

        ("Remaining", "ar") => "المتبقي للأذان",
        ("Remaining", "fr") => "Temps restant",
        ("Remaining", _) => "Time remaining",

        ("SourceHabous", "ar") => "وزارة الأوقاف والشؤون الإسلامية · المغرب",
        ("SourceHabous", "fr") => "Ministère des Habous · Officiel Maroc",
        ("SourceHabous", _) => "Official Ministry of Habous · Morocco",

        ("SourceAlAdhan", "ar") => "مواقيت عالمية · AlAdhan",
        ("SourceAlAdhan", "fr") => "Horaires Mondiaux · AlAdhan",
        ("SourceAlAdhan", _) => "Worldwide API · AlAdhan",

        ("SourceOffline", "ar") => "حساب فلكي محلي بدون إنترنت",
        ("SourceOffline", "fr") => "Calcul Astronomique Hors-Ligne",
        ("SourceOffline", _) => "Offline Astronomical Engine",

        ("TabDashboard", "ar") => "اليوم والقبلة",
        ("TabDashboard", "fr") => "Aujourd'hui & Qibla",
        ("TabDashboard", _) => "Today",

        ("TabLocation", "ar") => "المدينة والحساب",
        ("TabLocation", "fr") => "Ville & Méthode",
        ("TabLocation", _) => "Location",

        ("TabCalendar", "ar") => "الجدول الشهري",
        ("TabCalendar", "fr") => "Calendrier Mensuel",
        ("TabCalendar", _) => "Month",

        ("TabWidgets", "ar") => "الأدوات وشاشة القفل",
        ("TabWidgets", "fr") => "Widgets & Écran Verrouillé",
        ("TabWidgets", _) => "Widgets",

        ("QiblaTitle", "ar") => "اتجاه القبلة",
        ("QiblaTitle", "fr") => "Direction de la Qibla",
        ("QiblaTitle", _) => "Qibla direction",

        ("OpenStudio", "ar") => "فتح تطبيق عبادة",
        ("OpenStudio", "fr") => "Ouvrir 3ibada Studio",
        ("OpenStudio", _) => "Open 3ibada Studio",

        ("EcoBadge", "ar") => "وضع توفير البطارية نشط · 0% معالج",
        ("EcoBadge", "fr") => "Mode Éco Batterie Actif · 0% CPU",
        ("EcoBadge", _) => "Low-power mode",

        _ => key
    };

    public static string SourceBadge(ScheduleDataSource src, string lang) => src switch
    {
        ScheduleDataSource.OfficialMoroccoHabous => Get("SourceHabous", lang),
        ScheduleDataSource.AlAdhanGlobalApi => Get("SourceAlAdhan", lang),
        _ => Get("SourceOffline", lang)
    };

    public static string CityDisplay(LocationProfile loc, string lang) =>
        IsRtl(lang) && !string.IsNullOrWhiteSpace(loc.CityNameAr)
            ? loc.CityNameAr
            : loc.CityName;

    public static string FormatTime(TimeOnly time, bool use24Hour) =>
        use24Hour ? time.ToString("HH:mm") : time.ToString("hh:mm tt");

    /// <summary>Human countdown such as "in 5 h 19 min" / "dans 5 h 19 min" / "بعد 5 س 19 د".</summary>
    public static string Remaining(TimeSpan span, string lang)
    {
        if (span < TimeSpan.Zero) span = TimeSpan.Zero;
        int h = (int)span.TotalHours;
        int m = span.Minutes;
        bool lessThanMinute = span.TotalMinutes < 1;
        return NormalizeLang(lang) switch
        {
            "ar" => lessThanMinute ? "بعد أقل من دقيقة" : h > 0 ? $"بعد {h} س {m} د" : $"بعد {m} د",
            "fr" => lessThanMinute ? "dans moins d'une min" : h > 0 ? $"dans {h} h {m} min" : $"dans {m} min",
            _ => lessThanMinute ? "in under a minute" : h > 0 ? $"in {h} h {m} min" : $"in {m} min"
        };
    }

    private static string NormalizeLang(string? lang) =>
        lang?.Trim().ToLowerInvariant() switch
        {
            "ar" => "ar",
            "fr" => "fr",
            _ => "en"
        };
}
