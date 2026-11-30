using System.Collections.Concurrent;
using System.Text.Json;
using Ibada.Core.Calculation;
using Ibada.Core.Models;
using Ibada.Core.Providers;

namespace Ibada.Core.Services;

public sealed class PrayerScheduleService
{
    private readonly HttpClient _http;
    private readonly string _cacheDir;
    private readonly ConcurrentDictionary<string, IReadOnlyList<DailyPrayerSchedule>> _memoryCache = new();

    private static readonly JsonSerializerOptions JsonOpts = new()
    {
        WriteIndented = false
    };

    public PrayerScheduleService(HttpClient http, string? cacheDirectory = null)
    {
        _http = http;
        _cacheDir = cacheDirectory ?? Path.Combine(
            Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
            "3ibada",
            "cache");
        Directory.CreateDirectory(_cacheDir);
    }

    public async Task<(DailyPrayerSchedule Today, DailyPrayerSchedule Tomorrow)> GetTodayAndTomorrowAsync(
        LocationProfile location,
        DateTime localNow,
        CancellationToken ct = default)
    {
        var todayDate = DateOnly.FromDateTime(localNow);
        var tomorrowDate = todayDate.AddDays(1);

        var currentMonth = await GetMonthScheduleAsync(location, todayDate.Year, todayDate.Month, ct);
        var today = currentMonth.FirstOrDefault(d => d.Date == todayDate)
                    ?? AstronomicalPrayerCalculator.CalculateDay(todayDate, location);

        IReadOnlyList<DailyPrayerSchedule> nextMonth = tomorrowDate.Month == todayDate.Month
            ? currentMonth
            : await GetMonthScheduleAsync(location, tomorrowDate.Year, tomorrowDate.Month, ct);

        var tomorrow = nextMonth.FirstOrDefault(d => d.Date == tomorrowDate)
                       ?? AstronomicalPrayerCalculator.CalculateDay(tomorrowDate, location);

        return (today, tomorrow);
    }

    public async Task<IReadOnlyList<DailyPrayerSchedule>> GetMonthScheduleAsync(
        LocationProfile location,
        int year,
        int month,
        CancellationToken ct = default)
    {
        string cacheKey = BuildCacheKey(location, year, month);
        if (_memoryCache.TryGetValue(cacheKey, out var mem))
            return ApplyOffsetsList(mem, location.MinuteOffsets);

        // Disk cache check (zero network / zero battery!)
        var diskFile = Path.Combine(_cacheDir, $"{cacheKey}.json");
        if (File.Exists(diskFile))
        {
            try
            {
                var json = await File.ReadAllTextAsync(diskFile, ct);
                var cached = JsonSerializer.Deserialize<List<DailyPrayerSchedule>>(json, JsonOpts);
                if (cached is { Count: > 0 })
                {
                    _memoryCache[cacheKey] = cached;
                    return ApplyOffsetsList(cached, location.MinuteOffsets);
                }
            }
            catch
            {
                // Re-fetch if cache file corrupted
            }
        }

        IReadOnlyList<DailyPrayerSchedule> baseSchedule = [];

        // Tier 1: Official Morocco Ministry of Habous (190 cities + official Hijri crescent moon-sighting)
        if (location.IsMoroccoOfficial)
        {
            baseSchedule = await TryLoadOfficialHabousMonthAsync(location.HabousCode, year, month, ct);
        }

        // Tier 2: AlAdhan Global REST Calendar API (Method 21 for Morocco future months, or worldwide method)
        if (baseSchedule.Count == 0)
        {
            try
            {
                baseSchedule = await AlAdhanProvider.FetchMonthlyCalendarAsync(_http, location, year, month, ct);
            }
            catch
            {
                baseSchedule = [];
            }
        }

        // Persist network result to monthly disk cache
        if (baseSchedule.Count > 0)
        {
            _memoryCache[cacheKey] = baseSchedule;
            try
            {
                await File.WriteAllTextAsync(diskFile, JsonSerializer.Serialize(baseSchedule, JsonOpts), ct);
            }
            catch
            {
                // Ignore disk write failure
            }

            return ApplyOffsetsList(baseSchedule, location.MinuteOffsets);
        }

        // Tier 3: 100% Offline Astronomical Engine (instant, never fails)
        int daysInMonth = DateTime.DaysInMonth(year, month);
        var offlineList = new List<DailyPrayerSchedule>(daysInMonth);
        var zeroOffsetLoc = location with { MinuteOffsets = new PrayerMinuteOffsets() };
        for (int d = 1; d <= daysInMonth; d++)
        {
            offlineList.Add(AstronomicalPrayerCalculator.CalculateDay(new DateOnly(year, month, d), zeroOffsetLoc));
        }

        return ApplyOffsetsList(offlineList, location.MinuteOffsets);
    }

    private async Task<IReadOnlyList<DailyPrayerSchedule>> TryLoadOfficialHabousMonthAsync(
        int habousCode,
        int year,
        int month,
        CancellationToken ct)
    {
        try
        {
            string rawMonthPath = Path.Combine(_cacheDir, $"habous_raw_{year:D4}_{month:D2}.js");
            string rawHijriPath = Path.Combine(_cacheDir, $"habous_hijri_{year:D4}_{month:D2}.js");

            string? rawMonthJs = File.Exists(rawMonthPath)
                ? await File.ReadAllTextAsync(rawMonthPath, ct)
                : null;

            if (string.IsNullOrWhiteSpace(rawMonthJs))
            {
                rawMonthJs = await HabousProvider.FetchMonthlyRawJsAsync(_http, year, month, ct);
                if (!string.IsNullOrWhiteSpace(rawMonthJs))
                    await File.WriteAllTextAsync(rawMonthPath, rawMonthJs, ct);
            }

            if (string.IsNullOrWhiteSpace(rawMonthJs))
                return [];

            string? rawHijriJs = File.Exists(rawHijriPath)
                ? await File.ReadAllTextAsync(rawHijriPath, ct)
                : null;

            if (string.IsNullOrWhiteSpace(rawHijriJs))
            {
                rawHijriJs = await HabousProvider.FetchHijriRawJsAsync(_http, ct);
                if (!string.IsNullOrWhiteSpace(rawHijriJs))
                    await File.WriteAllTextAsync(rawHijriPath, rawHijriJs, ct);
            }

            return HabousProvider.ParseMonthlyScheduleJs(rawMonthJs, habousCode, rawHijriJs);
        }
        catch
        {
            return [];
        }
    }

    private static IReadOnlyList<DailyPrayerSchedule> ApplyOffsetsList(
        IReadOnlyList<DailyPrayerSchedule> list,
        PrayerMinuteOffsets offsets)
    {
        if (offsets.IsZero) return list;
        return list.Select(d => d.ApplyOffsets(offsets)).ToList();
    }

    private static string BuildCacheKey(LocationProfile loc, int year, int month)
    {
        if (loc.IsMoroccoOfficial)
            return $"ma_habous_{loc.HabousCode}_{year:D4}_{month:D2}";

        return $"global_{loc.Latitude:F3}_{loc.Longitude:F3}_m{(int)loc.Method}_s{(int)loc.AsrSchool}_{year:D4}_{month:D2}"
            .Replace('-', 'n')
            .Replace('.', '_');
    }
}
