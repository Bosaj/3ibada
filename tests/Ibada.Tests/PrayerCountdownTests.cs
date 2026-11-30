using Ibada.Core.Models;
using Ibada.Core.Services;
using Xunit;

namespace Ibada.Tests;

public class PrayerCountdownTests
{
    private static DailyPrayerSchedule MakeSchedule(DateOnly date) => new(
        Date: date,
        Fajr: new TimeOnly(5, 40),
        Chorouq: new TimeOnly(7, 11),
        Dhuhr: new TimeOnly(12, 21),
        Asr: new TimeOnly(15, 0),
        Maghrib: new TimeOnly(17, 22),
        Isha: new TimeOnly(18, 42),
        Hijri: new HijriDateInfo(19, 6, 1448, "جمادى الآخرة", "Jumada Al-Akhira", false),
        Source: ScheduleDataSource.OfficialMoroccoHabous);

    [Fact]
    public void Evaluate_BetweenFajrAndDhuhr_SkipsChorouqAsObligatoryTarget()
    {
        var today = MakeSchedule(new DateOnly(2026, 11, 30));
        var tomorrow = MakeSchedule(new DateOnly(2026, 12, 1));

        // At 06:30 (before Chorouq 07:11), next obligatory Salat is Dhuhr (12:21), NOT Chorouq!
        var snap = PrayerCountdownEngine.Evaluate(
            new DateTime(2026, 11, 30, 6, 30, 0),
            today,
            tomorrow);

        Assert.Equal(PrayerKind.Fajr, snap.CurrentPrayer);
        Assert.Equal(PrayerKind.Dhuhr, snap.NextPrayer);
        Assert.Equal(TimeSpan.FromHours(5) + TimeSpan.FromMinutes(51), snap.Remaining);
    }

    [Fact]
    public void Evaluate_AfterIshaBeforeMidnight_ResolvesNextPrayerToTomorrowsFajr()
    {
        var today = MakeSchedule(new DateOnly(2026, 11, 30));
        var tomorrow = MakeSchedule(new DateOnly(2026, 12, 1)) with { Fajr = new TimeOnly(5, 41) };

        var snap = PrayerCountdownEngine.Evaluate(
            new DateTime(2026, 11, 30, 23, 50, 0),
            today,
            tomorrow);

        Assert.Equal(PrayerKind.Isha, snap.CurrentPrayer);
        Assert.Equal(PrayerKind.Fajr, snap.NextPrayer);
        Assert.Equal(new TimeSpan(5, 51, 0), snap.Remaining);
        Assert.InRange(snap.ProgressRatio, 0.45, 0.55);
    }
}
