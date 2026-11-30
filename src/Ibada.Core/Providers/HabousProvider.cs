using System.Globalization;
using System.Text.Json;
using System.Text.RegularExpressions;
using Ibada.Core.Calculation;
using Ibada.Core.Models;

namespace Ibada.Core.Providers;

public static partial class HabousProvider
{
    public const string BaseUrl = "https://www.habous.gov.ma/data";

    public static async Task<string?> FetchMonthlyRawJsAsync(HttpClient http, int year, int month, CancellationToken ct = default)
    {
        var url = $"{BaseUrl}/horaires-{year:D4}-{month:D2}.js";
        using var resp = await http.GetAsync(url, ct);
        if (!resp.IsSuccessStatusCode)
            return null;
        return await resp.Content.ReadAsStringAsync(ct);
    }

    public static async Task<string?> FetchHijriRawJsAsync(HttpClient http, CancellationToken ct = default)
    {
        var url = $"{BaseUrl}/hijri.js";
        using var resp = await http.GetAsync(url, ct);
        if (!resp.IsSuccessStatusCode)
            return null;
        return await resp.Content.ReadAsStringAsync(ct);
    }

    public static IReadOnlyList<DailyPrayerSchedule> ParseMonthlyScheduleJs(
        string habousJs,
        int habousCode,
        string? hijriJs = null)
    {
        if (habousCode == 303) habousCode = 94;

        int firstBrace = habousJs.IndexOf('{');
        int lastBrace = habousJs.LastIndexOf('}');
        if (firstBrace < 0 || lastBrace <= firstBrace)
            return [];

        var jsonPayload = habousJs.Substring(firstBrace, lastBrace - firstBrace + 1);
        using var doc = JsonDocument.Parse(jsonPayload);
        var root = doc.RootElement;

        int year = root.GetProperty("annee").GetInt32();
        int month = root.GetProperty("mois").GetInt32();
        var villes = root.GetProperty("villes");

        var hijriAnnouncements = !string.IsNullOrWhiteSpace(hijriJs)
            ? ParseHijriAnnouncementsJs(hijriJs)
            : [];

        foreach (var ville in villes.EnumerateArray())
        {
            if (ville.GetProperty("c").GetInt32() != habousCode)
                continue;

            var horaires = ville.GetProperty("h");
            var result = new List<DailyPrayerSchedule>(horaires.GetArrayLength());
            int dayNum = 1;

            foreach (var row in horaires.EnumerateArray())
            {
                if (dayNum > DateTime.DaysInMonth(year, month))
                    break;

                var date = new DateOnly(year, month, dayNum);
                var hijri = ResolveMoroccanHijri(date, hijriAnnouncements)
                            ?? HijriCalendarHelper.FromGregorian(date, dayAdjustment: -1);

                result.Add(new DailyPrayerSchedule(
                    Date: date,
                    Fajr: ParseHhMm(row[0].GetString()),
                    Chorouq: ParseHhMm(row[1].GetString()),
                    Dhuhr: ParseHhMm(row[2].GetString()),
                    Asr: ParseHhMm(row[3].GetString()),
                    Maghrib: ParseHhMm(row[4].GetString()),
                    Isha: ParseHhMm(row[5].GetString()),
                    Hijri: hijri,
                    Source: ScheduleDataSource.OfficialMoroccoHabous));

                dayNum++;
            }

            return result;
        }

        return [];
    }

    public static IReadOnlyList<HabousHijriMonthEntry> ParseHijriAnnouncementsJs(string hijriJs)
    {
        var list = new List<HabousHijriMonthEntry>();
        foreach (Match m in HijriEntryRegex().Matches(hijriJs))
        {
            if (!DateOnly.TryParseExact(m.Groups["debut"].Value, "yyyy-MM-dd", CultureInfo.InvariantCulture, DateTimeStyles.None, out var start))
                continue;

            int mois = int.Parse(m.Groups["mois"].Value, CultureInfo.InvariantCulture);
            int annee = int.Parse(m.Groups["annee"].Value, CultureInfo.InvariantCulture);
            string dureeRaw = m.Groups["duree"].Value;
            int? duree = dureeRaw == "null" ? null : int.Parse(dureeRaw, CultureInfo.InvariantCulture);

            list.Add(new HabousHijriMonthEntry(start, mois, annee, duree));
        }

        return list;
    }

    public static HijriDateInfo? ResolveMoroccanHijri(DateOnly date, IReadOnlyList<HabousHijriMonthEntry> announcements)
    {
        if (announcements.Count == 0)
            return null;

        for (int i = announcements.Count - 1; i >= 0; i--)
        {
            var e = announcements[i];
            int dayOffset = date.DayNumber - e.StartGregorian.DayNumber + 1;
            if (dayOffset < 1)
                continue;

            int maxDays = e.DurationDays ?? 30;
            if (dayOffset > maxDays)
                return null;

            bool uncertain = e.DurationDays is null && dayOffset == 30;
            return HijriCalendarHelper.Create(dayOffset, e.HijriMonth, e.HijriYear, uncertain);
        }

        return null;
    }

    private static TimeOnly ParseHhMm(string? raw)
    {
        if (string.IsNullOrWhiteSpace(raw))
            return default;
        var span = raw.AsSpan().Trim();
        int colon = span.IndexOf(':');
        if (colon < 0)
            return default;
        int h = int.Parse(span[..colon], CultureInfo.InvariantCulture);
        int m = int.Parse(span[(colon + 1)..Math.Min(span.Length, colon + 3)], CultureInfo.InvariantCulture);
        return new TimeOnly(Math.Clamp(h, 0, 23), Math.Clamp(m, 0, 59));
    }

    [GeneratedRegex(@"debut\s*:\s*['""](?<debut>\d{4}-\d{2}-\d{2})['""]\s*,\s*mois\s*:\s*(?<mois>\d+)\s*,\s*annee\s*:\s*(?<annee>\d+)\s*,\s*duree\s*:\s*(?<duree>null|\d+)", RegexOptions.CultureInvariant)]
    private static partial Regex HijriEntryRegex();
}
