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
        ("NextPrayer", "fr") => "PROCHAINE PRIÈRE",
        ("NextPrayer", _) => "NEXT SALAT",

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
        ("TabDashboard", _) => "Today & Qibla",

        ("TabLocation", "ar") => "المدينة والحساب",
        ("TabLocation", "fr") => "Ville & Méthode",
        ("TabLocation", _) => "Location & API",

        ("TabCalendar", "ar") => "الجدول الشهري",
        ("TabCalendar", "fr") => "Calendrier Mensuel",
        ("TabCalendar", _) => "Monthly Timetable",

        ("TabWidgets", "ar") => "الأدوات وشاشة القفل",
        ("TabWidgets", "fr") => "Widgets & Écran Verrouillé",
        ("TabWidgets", _) => "Taskbar & Lock Screen",

        ("QiblaTitle", "ar") => "اتجاه القبلة",
        ("QiblaTitle", "fr") => "DIRECTION QIBLA",
        ("QiblaTitle", _) => "QIBLA DIRECTION",

        ("OpenStudio", "ar") => "فتح تطبيق عبادة",
        ("OpenStudio", "fr") => "Ouvrir 3ibada Studio",
        ("OpenStudio", _) => "Open 3ibada Studio",

        ("EcoBadge", "ar") => "وضع توفير البطارية نشط · 0% معالج",
        ("EcoBadge", "fr") => "Mode Éco Batterie Actif · 0% CPU",
        ("EcoBadge", _) => "Zero-Battery Eco Mode · 0% Idle CPU",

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

    private static string NormalizeLang(string? lang) =>
        lang?.Trim().ToLowerInvariant() switch
        {
            "ar" => "ar",
            "fr" => "fr",
            _ => "en"
        };
}
