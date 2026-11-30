using Ibada.Core.Models;

namespace Ibada.Core.Calculation;

public static class AstronomicalPrayerCalculator
{
    private readonly record struct MethodParams(
        double FajrAngle,
        double IshaAngle,
        int? IshaFixedMinutesAfterMaghrib = null,
        int DhuhrExtraMinutes = 1,
        int MaghribExtraMinutes = 0);

    public static DailyPrayerSchedule CalculateDay(DateOnly date, LocationProfile location)
    {
        double lat = location.Latitude;
        double lon = location.Longitude;
        double tzHours = location.ResolveUtcOffsetHours(date);
        var method = GetMethodParams(location.Method);

        double jd = ToJulianDay(date.Year, date.Month, date.Day) - lon / (15.0 * 24.0);
        var (declination, eqTimeHours) = ComputeSolarCoordinates(jd + 0.5);

        // Solar transit (Dhuhr) in local hours [0..24)
        double transit = 12.0 + tzHours - (lon / 15.0) - eqTimeHours;

        double sunriseOffset = ComputeSunAngleOffsetHours(lat, declination, -0.833);
        double sunrise = transit - sunriseOffset;
        double sunset = transit + sunriseOffset;

        // Night length for high-latitude safety (Seventh of Night rule if angle unreachable)
        double nightDuration = 24.0 - (sunset - sunrise);

        double fajrOffset = TryComputeAngleOffset(lat, declination, -method.FajrAngle, nightDuration * (method.FajrAngle / 60.0));
        double fajr = transit - fajrOffset;

        double dhuhr = transit + (method.DhuhrExtraMinutes / 60.0);
        double maghrib = sunset + (method.MaghribExtraMinutes / 60.0);

        double shadowFactor = location.AsrSchool == AsrJuristicSchool.Hanafi ? 2.0 : 1.0;
        double asrAltitudeDeg = RadToDeg(Math.Atan(1.0 / (shadowFactor + Math.Tan(DegToRad(Math.Abs(lat - declination))))));
        double asrOffset = ComputeSunAngleOffsetHours(lat, declination, asrAltitudeDeg);
        double asr = transit + asrOffset;

        double isha;
        var hijri = HijriCalendarHelper.FromGregorian(date, location.IsMoroccoOfficial ? -1 : 0);
        if (method.IshaFixedMinutesAfterMaghrib.HasValue)
        {
            int mins = method.IshaFixedMinutesAfterMaghrib.Value;
            if (location.Method == CalculationMethodKind.UmmAlQura && hijri.Month == 9)
                mins = 120; // Umm Al-Qura adds 30 min in Ramadan
            isha = maghrib + (mins / 60.0);
        }
        else
        {
            double ishaOffset = TryComputeAngleOffset(lat, declination, -method.IshaAngle, nightDuration * (method.IshaAngle / 60.0));
            isha = transit + ishaOffset;
        }

        var rawSchedule = new DailyPrayerSchedule(
            Date: date,
            Fajr: HoursToTimeOnly(fajr),
            Chorouq: HoursToTimeOnly(sunrise),
            Dhuhr: HoursToTimeOnly(dhuhr),
            Asr: HoursToTimeOnly(asr),
            Maghrib: HoursToTimeOnly(maghrib),
            Isha: HoursToTimeOnly(isha),
            Hijri: hijri,
            Source: ScheduleDataSource.OfflineAstronomical);

        return rawSchedule.ApplyOffsets(location.MinuteOffsets);
    }

    private static MethodParams GetMethodParams(CalculationMethodKind method) => method switch
    {
        CalculationMethodKind.MoroccoHabous => new(19.0, 17.0, null, DhuhrExtraMinutes: 5, MaghribExtraMinutes: 4),
        CalculationMethodKind.MuslimWorldLeague => new(18.0, 17.0),
        CalculationMethodKind.Isna => new(15.0, 15.0),
        CalculationMethodKind.UmmAlQura => new(18.5, 0.0, IshaFixedMinutesAfterMaghrib: 90),
        CalculationMethodKind.Egyptian => new(19.5, 17.5),
        CalculationMethodKind.Karachi => new(18.0, 18.0),
        CalculationMethodKind.GulfRegion => new(19.5, 0.0, IshaFixedMinutesAfterMaghrib: 90),
        CalculationMethodKind.Kuwait => new(18.0, 17.5),
        CalculationMethodKind.Qatar => new(18.0, 0.0, IshaFixedMinutesAfterMaghrib: 90),
        CalculationMethodKind.SingaporeMuis => new(20.0, 18.0),
        CalculationMethodKind.UoifFrance => new(12.0, 12.0),
        CalculationMethodKind.DiyanetTurkey => new(18.0, 17.0, null, DhuhrExtraMinutes: 5, MaghribExtraMinutes: 2),
        CalculationMethodKind.MoonsightingCommittee => new(18.0, 18.0, null, DhuhrExtraMinutes: 5, MaghribExtraMinutes: 3),
        CalculationMethodKind.Dubai => new(18.2, 18.2, null, DhuhrExtraMinutes: 3, MaghribExtraMinutes: 3),
        _ => new(18.0, 17.0)
    };

    private static (double DeclinationDeg, double EquationOfTimeHours) ComputeSolarCoordinates(double jd)
    {
        double d = jd - 2451545.0;
        double g = FixAngle(357.529 + 0.98560028 * d);
        double q = FixAngle(280.459 + 0.98564736 * d);
        double l = FixAngle(q + 1.915 * Math.Sin(DegToRad(g)) + 0.020 * Math.Sin(DegToRad(2.0 * g)));
        double e = 23.439 - 0.00000036 * d;

        double ra = RadToDeg(Math.Atan2(Math.Cos(DegToRad(e)) * Math.Sin(DegToRad(l)), Math.Cos(DegToRad(l)))) / 15.0;
        ra = FixHours(ra);

        double decl = RadToDeg(Math.Asin(Math.Sin(DegToRad(e)) * Math.Sin(DegToRad(l))));
        double eqTime = (q / 15.0) - ra;
        if (eqTime > 12.0) eqTime -= 24.0;
        if (eqTime < -12.0) eqTime += 24.0;

        return (decl, eqTime);
    }

    private static double ComputeSunAngleOffsetHours(double latDeg, double declDeg, double altitudeDeg)
    {
        double num = Math.Sin(DegToRad(altitudeDeg)) - Math.Sin(DegToRad(latDeg)) * Math.Sin(DegToRad(declDeg));
        double den = Math.Cos(DegToRad(latDeg)) * Math.Cos(DegToRad(declDeg));
        double cosH = Math.Clamp(num / den, -1.0, 1.0);
        return RadToDeg(Math.Acos(cosH)) / 15.0;
    }

    private static double TryComputeAngleOffset(double latDeg, double declDeg, double altitudeDeg, double highLatFallbackOffset)
    {
        double num = Math.Sin(DegToRad(altitudeDeg)) - Math.Sin(DegToRad(latDeg)) * Math.Sin(DegToRad(declDeg));
        double den = Math.Cos(DegToRad(latDeg)) * Math.Cos(DegToRad(declDeg));
        double ratio = num / den;
        if (ratio < -1.0 || ratio > 1.0 || Math.Abs(latDeg) >= 48.5)
        {
            if (ratio >= -1.0 && ratio <= 1.0)
            {
                double normal = RadToDeg(Math.Acos(ratio)) / 15.0;
                return Math.Min(normal, ComputeSunAngleOffsetHours(latDeg, declDeg, -0.833) + highLatFallbackOffset);
            }
            return ComputeSunAngleOffsetHours(latDeg, declDeg, -0.833) + highLatFallbackOffset;
        }

        return RadToDeg(Math.Acos(ratio)) / 15.0;
    }

    private static double ToJulianDay(int year, int month, int day)
    {
        if (month <= 2)
        {
            year -= 1;
            month += 12;
        }
        int a = year / 100;
        int b = 2 - a + (a / 4);
        return Math.Floor(365.25 * (year + 4716)) + Math.Floor(30.6001 * (month + 1)) + day + b - 1524.5;
    }

    private static TimeOnly HoursToTimeOnly(double hours)
    {
        double normalized = FixHours(hours + (0.5 / 60.0)); // round to nearest minute
        int h = (int)Math.Floor(normalized);
        int m = (int)Math.Floor((normalized - h) * 60.0);
        return new TimeOnly(Math.Clamp(h, 0, 23), Math.Clamp(m, 0, 59));
    }

    private static double FixAngle(double a)
    {
        a -= 360.0 * Math.Floor(a / 360.0);
        return a < 0 ? a + 360.0 : a;
    }

    private static double FixHours(double h)
    {
        h -= 24.0 * Math.Floor(h / 24.0);
        return h < 0 ? h + 24.0 : h;
    }

    private static double DegToRad(double deg) => deg * Math.PI / 180.0;
    private static double RadToDeg(double rad) => rad * 180.0 / Math.PI;
}
