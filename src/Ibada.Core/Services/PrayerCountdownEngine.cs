using Ibada.Core.Models;

namespace Ibada.Core.Services;

public static class PrayerCountdownEngine
{
    private static readonly PrayerKind[] ObligatoryPrayers =
    [
        PrayerKind.Fajr,
        PrayerKind.Dhuhr,
        PrayerKind.Asr,
        PrayerKind.Maghrib,
        PrayerKind.Isha
    ];

    public static PrayerCountdownSnapshot Evaluate(
        DateTime now,
        DailyPrayerSchedule today,
        DailyPrayerSchedule tomorrow)
    {
        var todayDate = today.Date;
        var tomorrowDate = tomorrow.Date;

        // Build chronological obligatory prayer instants surrounding `now`
        DateTime? previousInstant = null;
        PrayerKind currentPrayer = PrayerKind.Isha;

        foreach (var kind in ObligatoryPrayers)
        {
            var dt = todayDate.ToDateTime(today.GetTime(kind));
            if (dt > now)
            {
                // Found next obligatory Salat today
                var prevDt = previousInstant ?? todayDate.AddDays(-1).ToDateTime(today.Isha);
                return BuildSnapshot(now, currentPrayer, prevDt, kind, today.GetTime(kind), dt);
            }

            previousInstant = dt;
            currentPrayer = kind;
        }

        // Past today's Isha -> next obligatory Salat is tomorrow's Fajr
        var todayIshaDt = todayDate.ToDateTime(today.Isha);
        var tomorrowFajrDt = tomorrowDate.ToDateTime(tomorrow.Fajr);
        return BuildSnapshot(now, PrayerKind.Isha, todayIshaDt, PrayerKind.Fajr, tomorrow.Fajr, tomorrowFajrDt);
    }

    public static string FormatCountdown(TimeSpan remaining, bool includeSeconds = false)
    {
        if (remaining < TimeSpan.Zero)
            remaining = TimeSpan.Zero;

        int hours = (int)remaining.TotalHours;
        int minutes = remaining.Minutes;
        int seconds = remaining.Seconds;

        if (includeSeconds)
            return $"-{hours:D2}:{minutes:D2}:{seconds:D2}";

        return hours > 0
            ? $"-{hours:D2}h {minutes:D2}m"
            : $"-{minutes:D2}m";
    }

    private static PrayerCountdownSnapshot BuildSnapshot(
        DateTime now,
        PrayerKind current,
        DateTime previousDt,
        PrayerKind next,
        TimeOnly nextTime,
        DateTime nextDt)
    {
        var remaining = nextDt - now;
        if (remaining < TimeSpan.Zero)
            remaining = TimeSpan.Zero;

        double totalWindow = Math.Max(1.0, (nextDt - previousDt).TotalSeconds);
        double elapsed = Math.Clamp((now - previousDt).TotalSeconds, 0.0, totalWindow);
        double progress = Math.Clamp(elapsed / totalWindow, 0.0, 1.0);

        return new PrayerCountdownSnapshot(
            CurrentPrayer: current,
            NextPrayer: next,
            NextPrayerTime: nextTime,
            NextPrayerDateTime: nextDt,
            Remaining: remaining,
            ProgressRatio: progress);
    }
}
