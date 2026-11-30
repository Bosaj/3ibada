using Ibada.Core.Calculation;
using Ibada.Core.Models;
using Xunit;

namespace Ibada.Tests;

public class AstronomicalCalculatorTests
{
    [Fact]
    public void CalculateDay_CasablancaMoroccoMethod21_MatchesOfficialTimesWithinMinutes()
    {
        // Casablanca (33.5731, -7.5898), Nov 30, 2026, UTC+0
        var location = new LocationProfile
        {
            CityName = "Casablanca",
            CountryName = "Morocco",
            Latitude = 33.5731,
            Longitude = -7.5898,
            UtcOffsetMinutes = 0,
            Method = CalculationMethodKind.MoroccoHabous,
            AsrSchool = AsrJuristicSchool.Standard
        };

        var day = AstronomicalPrayerCalculator.CalculateDay(new DateOnly(2026, 11, 30), location);

        // Official Casablanca Nov 30 is ~05:42 Fajr, ~07:15 Sunrise, ~12:24 Dhuhr, ~15:04 Asr, ~17:27 Maghrib, ~18:45 Isha
        Assert.InRange(day.Fajr.ToTimeSpan().TotalMinutes, 5 * 60 + 35, 5 * 60 + 50);
        Assert.InRange(day.Chorouq.ToTimeSpan().TotalMinutes, 7 * 60 + 5, 7 * 60 + 22);
        Assert.InRange(day.Dhuhr.ToTimeSpan().TotalMinutes, 12 * 60 + 18, 12 * 60 + 32);
        Assert.InRange(day.Asr.ToTimeSpan().TotalMinutes, 14 * 60 + 58, 15 * 60 + 12);
        Assert.InRange(day.Maghrib.ToTimeSpan().TotalMinutes, 17 * 60 + 18, 17 * 60 + 34);
        Assert.InRange(day.Isha.ToTimeSpan().TotalMinutes, 18 * 60 + 36, 18 * 60 + 52);
    }

    [Fact]
    public void CalculateDay_HanafiAsrIsLaterThanStandardAsr()
    {
        var baseLoc = new LocationProfile
        {
            CityName = "Istanbul",
            CountryName = "Turkey",
            Latitude = 41.0082,
            Longitude = 28.9784,
            UtcOffsetMinutes = 180,
            Method = CalculationMethodKind.DiyanetTurkey,
            AsrSchool = AsrJuristicSchool.Standard
        };

        var standard = AstronomicalPrayerCalculator.CalculateDay(new DateOnly(2026, 11, 30), baseLoc);
        var hanafi = AstronomicalPrayerCalculator.CalculateDay(
            new DateOnly(2026, 11, 30),
            baseLoc with { AsrSchool = AsrJuristicSchool.Hanafi });

        Assert.True(hanafi.Asr > standard.Asr);
    }

    [Fact]
    public void CalculateQibla_CasablancaPointsEastSoutheastTowardsMakkah()
    {
        var qibla = QiblaCalculator.Compute(33.5731, -7.5898);
        // Casablanca Qibla bearing is ~93.8 degrees (E) and Great-Circle distance is ~4,824 km
        Assert.InRange(qibla.BearingDegrees, 92.5, 95.5);
        Assert.InRange(qibla.DistanceKm, 4800, 4850);
    }
}
