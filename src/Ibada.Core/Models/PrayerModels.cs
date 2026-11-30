namespace Ibada.Core.Models;

public enum PrayerKind
{
    Fajr = 0,
    Chorouq = 1,
    Dhuhr = 2,
    Asr = 3,
    Maghrib = 4,
    Isha = 5
}

public enum CalculationMethodKind
{
    Karachi = 1,
    Isna = 2,
    MuslimWorldLeague = 3,
    UmmAlQura = 4,
    Egyptian = 5,
    GulfRegion = 8,
    Kuwait = 9,
    Qatar = 10,
    SingaporeMuis = 11,
    UoifFrance = 12,
    DiyanetTurkey = 13,
    MoonsightingCommittee = 15,
    Dubai = 16,
    MoroccoHabous = 21
}

public enum AsrJuristicSchool
{
    Standard = 0, // Maliki, Shafi'i, Hanbali (shadow = 1x)
    Hanafi = 1    // Hanafi (shadow = 2x)
}

public enum ScheduleDataSource
{
    OfficialMoroccoHabous = 0,
    AlAdhanGlobalApi = 1,
    OfflineAstronomical = 2
}

public enum AppThemeKind
{
    ZelligeObsidian = 0,
    FesAlabaster = 1
}

public enum LockScreenPlacement
{
    BottomRight = 0,
    BottomCenter = 1
}

public enum AdhanSoundMode
{
    SacredChime = 0,
    MoroccanMelodicTone = 1,
    CustomAudioFile = 2,
    SilentNotification = 3
}

public sealed record HijriDateInfo(
    int Day,
    int Month,
    int Year,
    string MonthNameAr,
    string MonthNameLatn,
    bool IsUncertain30th = false)
{
    public string FormatArabic() => IsUncertain30th
        ? "حسب نتيجة المراقبة"
        : $"{Day} {MonthNameAr} {Year}هـ";

    public string FormatLatin() => IsUncertain30th
        ? $"29/30 {MonthNameLatn} {Year} AH (Moon Sighting)"
        : $"{Day} {MonthNameLatn} {Year} AH";
}

public sealed record PrayerMinuteOffsets(
    int Fajr = 0,
    int Chorouq = 0,
    int Dhuhr = 0,
    int Asr = 0,
    int Maghrib = 0,
    int Isha = 0)
{
    public bool IsZero => Fajr == 0 && Chorouq == 0 && Dhuhr == 0 && Asr == 0 && Maghrib == 0 && Isha == 0;
}

public sealed record DailyPrayerSchedule(
    DateOnly Date,
    TimeOnly Fajr,
    TimeOnly Chorouq,
    TimeOnly Dhuhr,
    TimeOnly Asr,
    TimeOnly Maghrib,
    TimeOnly Isha,
    HijriDateInfo Hijri,
    ScheduleDataSource Source)
{
    public TimeOnly GetTime(PrayerKind kind) => kind switch
    {
        PrayerKind.Fajr => Fajr,
        PrayerKind.Chorouq => Chorouq,
        PrayerKind.Dhuhr => Dhuhr,
        PrayerKind.Asr => Asr,
        PrayerKind.Maghrib => Maghrib,
        PrayerKind.Isha => Isha,
        _ => Fajr
    };

    public DailyPrayerSchedule ApplyOffsets(PrayerMinuteOffsets offsets)
    {
        if (offsets.IsZero) return this;
        return this with
        {
            Fajr = Fajr.AddMinutes(offsets.Fajr),
            Chorouq = Chorouq.AddMinutes(offsets.Chorouq),
            Dhuhr = Dhuhr.AddMinutes(offsets.Dhuhr),
            Asr = Asr.AddMinutes(offsets.Asr),
            Maghrib = Maghrib.AddMinutes(offsets.Maghrib),
            Isha = Isha.AddMinutes(offsets.Isha)
        };
    }
}

public sealed record MoroccoCityEntry(
    int HabousCode,
    string NameAr,
    string NameLatn,
    double Latitude,
    double Longitude,
    string Region);

public sealed record LocationProfile
{
    public bool IsMoroccoOfficial { get; init; } = true;
    public int HabousCode { get; init; } = 58; // Casablanca default
    public string CityName { get; init; } = "Casablanca";
    public string CityNameAr { get; init; } = "الدار البيضاء";
    public string CountryName { get; init; } = "Morocco";
    public double Latitude { get; init; } = 33.5731;
    public double Longitude { get; init; } = -7.5898;
    public int? UtcOffsetMinutes { get; init; } = 0;
    public string? TimeZoneId { get; init; } = "Morocco Standard Time";
    public CalculationMethodKind Method { get; init; } = CalculationMethodKind.MoroccoHabous;
    public AsrJuristicSchool AsrSchool { get; init; } = AsrJuristicSchool.Standard;
    public PrayerMinuteOffsets MinuteOffsets { get; init; } = new();

    public double ResolveUtcOffsetHours(DateOnly date)
    {
        if (IsMoroccoOfficial)
        {
            // Morocco Decree 2.26.530: legal time = GMT (UTC+0)
            return 0.0;
        }

        if (UtcOffsetMinutes.HasValue)
        {
            return UtcOffsetMinutes.Value / 60.0;
        }

        if (!string.IsNullOrWhiteSpace(TimeZoneId))
        {
            try
            {
                var tz = TimeZoneInfo.FindSystemTimeZoneById(TimeZoneId);
                var dt = date.ToDateTime(new TimeOnly(12, 0));
                return tz.GetUtcOffset(dt).TotalHours;
            }
            catch
            {
                // Fall back to local offset or longitude estimate
            }
        }

        return Math.Round(Longitude / 15.0);
    }
}

public sealed record QiblaInfo(
    double BearingDegrees,
    double DistanceKm,
    string CardinalDirection);

public sealed record PrayerCountdownSnapshot(
    PrayerKind CurrentPrayer,
    PrayerKind NextPrayer,
    TimeOnly NextPrayerTime,
    DateTime NextPrayerDateTime,
    TimeSpan Remaining,
    double ProgressRatio);

public sealed record HabousHijriMonthEntry(
    DateOnly StartGregorian,
    int HijriMonth,
    int HijriYear,
    int? DurationDays);

public sealed class AppSettings
{
    public LocationProfile Location { get; set; } = new();
    public string Language { get; set; } = "en"; // "en", "fr", "ar"
    public AppThemeKind Theme { get; set; } = AppThemeKind.ZelligeObsidian;
    public bool Use24HourFormat { get; set; } = true;

    // Taskbar Pill Widget
    public bool TaskbarWidgetEnabled { get; set; } = true;
    public int TaskbarRightOffsetPx { get; set; } = 12;
    public bool TaskbarCompactMode { get; set; } = false;

    // Desktop Floating Widget
    public bool DesktopWidgetEnabled { get; set; } = true;
    public double? DesktopWidgetLeft { get; set; }
    public double? DesktopWidgetTop { get; set; }
    public double DesktopWidgetOpacity { get; set; } = 0.94;
    public bool DesktopWidgetLocked { get; set; } = false;

    // Lock Screen Live Widget
    public bool LockScreenWidgetEnabled { get; set; } = false;
    public LockScreenPlacement LockScreenPlacement { get; set; } = LockScreenPlacement.BottomRight;

    // Alerts & Startup
    public bool AutoStartWithWindows { get; set; } = false;
    public AdhanSoundMode SoundMode { get; set; } = AdhanSoundMode.MoroccanMelodicTone;
    public string? CustomAdhanFilePath { get; set; }
    public int PrePrayerReminderMinutes { get; set; } = 15;
    public Dictionary<PrayerKind, bool> EnabledAlerts { get; set; } = new()
    {
        [PrayerKind.Fajr] = true,
        [PrayerKind.Chorouq] = false,
        [PrayerKind.Dhuhr] = true,
        [PrayerKind.Asr] = true,
        [PrayerKind.Maghrib] = true,
        [PrayerKind.Isha] = true
    };
}
