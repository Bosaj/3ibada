using System.Globalization;
using System.Text.Json;
using Ibada.Core.Calculation;
using Ibada.Core.Models;

namespace Ibada.Core.Providers;

public static class AlAdhanProvider
{
    public const string BaseUrl = "https://api.aladhan.com/v1";

    public static async Task<IReadOnlyList<DailyPrayerSchedule>> FetchMonthlyCalendarAsync(
        HttpClient http,
        LocationProfile location,
        int year,
        int month,
        CancellationToken ct = default)
    {
        int methodId = (int)location.Method;
        int school = (int)location.AsrSchool;
        var lat = location.Latitude.ToString("F4", CultureInfo.InvariantCulture);
        var lon = location.Longitude.ToString("F4", CultureInfo.InvariantCulture);

        var url = $"{BaseUrl}/calendar/{year}/{month}?latitude={lat}&longitude={lon}&method={methodId}&school={school}";
        using var resp = await http.GetAsync(url, ct);
        if (!resp.IsSuccessStatusCode)
            return [];

        var json = await resp.Content.ReadAsStringAsync(ct);
        return ParseCalendarResponse(json);
    }

    public static IReadOnlyList<DailyPrayerSchedule> ParseCalendarResponse(string json)
    {
        using var doc = JsonDocument.Parse(json);
        if (!doc.RootElement.TryGetProperty("data", out var data) || data.ValueKind != JsonValueKind.Array)
            return [];

        var list = new List<DailyPrayerSchedule>(data.GetArrayLength());
        foreach (var item in data.EnumerateArray())
        {
            var timings = item.GetProperty("timings");
            var dateNode = item.GetProperty("date");
            var greg = dateNode.GetProperty("gregorian");
            var hijriNode = dateNode.GetProperty("hijri");

            int day = int.Parse(greg.GetProperty("day").GetString() ?? "1", CultureInfo.InvariantCulture);
            int month = greg.GetProperty("month").GetProperty("number").GetInt32();
            int year = int.Parse(greg.GetProperty("year").GetString() ?? "2026", CultureInfo.InvariantCulture);

            int hDay = int.Parse(hijriNode.GetProperty("day").GetString() ?? "1", CultureInfo.InvariantCulture);
            int hMonth = hijriNode.GetProperty("month").GetProperty("number").GetInt32();
            int hYear = int.Parse(hijriNode.GetProperty("year").GetString() ?? "1448", CultureInfo.InvariantCulture);

            var hijri = HijriCalendarHelper.Create(hDay, hMonth, hYear);

            list.Add(new DailyPrayerSchedule(
                Date: new DateOnly(year, month, day),
                Fajr: ParseAlAdhanTime(timings.GetProperty("Fajr").GetString()),
                Chorouq: ParseAlAdhanTime(timings.GetProperty("Sunrise").GetString()),
                Dhuhr: ParseAlAdhanTime(timings.GetProperty("Dhuhr").GetString()),
                Asr: ParseAlAdhanTime(timings.GetProperty("Asr").GetString()),
                Maghrib: ParseAlAdhanTime(timings.GetProperty("Maghrib").GetString()),
                Isha: ParseAlAdhanTime(timings.GetProperty("Isha").GetString()),
                Hijri: hijri,
                Source: ScheduleDataSource.AlAdhanGlobalApi));
        }

        return list;
    }

    private static TimeOnly ParseAlAdhanTime(string? raw)
    {
        if (string.IsNullOrWhiteSpace(raw))
            return default;

        // Example: "06:12 (CET)" or "05:42 (+00)"
        var span = raw.AsSpan().Trim();
        int space = span.IndexOf(' ');
        if (space > 0)
            span = span[..space];

        int colon = span.IndexOf(':');
        if (colon < 0)
            return default;

        int h = int.Parse(span[..colon], CultureInfo.InvariantCulture);
        int m = int.Parse(span[(colon + 1)..Math.Min(span.Length, colon + 3)], CultureInfo.InvariantCulture);
        return new TimeOnly(Math.Clamp(h, 0, 23), Math.Clamp(m, 0, 59));
    }
}
