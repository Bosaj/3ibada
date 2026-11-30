using System.Text.Json;
using Ibada.Core.Catalog;
using Ibada.Core.Models;

namespace Ibada.Core.Providers;

public static class WorldGeocodingClient
{
    public static async Task<IReadOnlyList<LocationProfile>> SearchWorldwideAsync(
        HttpClient http,
        string query,
        CancellationToken ct = default)
    {
        if (string.IsNullOrWhiteSpace(query))
            return WorldCityPresets.All;

        var results = new List<LocationProfile>();
        var norm = MoroccoCityCatalog.NormalizeSearchToken(query);

        // Include matching offline presets first for instant reliability
        foreach (var preset in WorldCityPresets.All)
        {
            if (MoroccoCityCatalog.NormalizeSearchToken(preset.CityName).Contains(norm, StringComparison.Ordinal) ||
                MoroccoCityCatalog.NormalizeSearchToken(preset.CityNameAr).Contains(norm, StringComparison.Ordinal) ||
                MoroccoCityCatalog.NormalizeSearchToken(preset.CountryName).Contains(norm, StringComparison.Ordinal))
            {
                results.Add(preset);
            }
        }

        if (query.Trim().Length < 2)
            return results;

        try
        {
            var encoded = Uri.EscapeDataString(query.Trim());
            var url = $"https://geocoding-api.open-meteo.com/v1/search?name={encoded}&count=10&language=en&format=json";
            using var resp = await http.GetAsync(url, ct);
            if (resp.IsSuccessStatusCode)
            {
                var json = await resp.Content.ReadAsStringAsync(ct);
                using var doc = JsonDocument.Parse(json);
                if (doc.RootElement.TryGetProperty("results", out var arr) && arr.ValueKind == JsonValueKind.Array)
                {
                    foreach (var item in arr.EnumerateArray())
                    {
                        var name = item.GetProperty("name").GetString() ?? "";
                        var country = item.TryGetProperty("country", out var cEl) ? cEl.GetString() ?? "" : "";
                        var countryCode = item.TryGetProperty("country_code", out var ccEl) ? ccEl.GetString() ?? "" : "";
                        double lat = item.GetProperty("latitude").GetDouble();
                        double lon = item.GetProperty("longitude").GetDouble();

                        // If Morocco, link directly to nearest official Habous city if possible
                        if (string.Equals(countryCode, "MA", StringComparison.OrdinalIgnoreCase))
                        {
                            var maMatch = MoroccoCityCatalog.Search(name).FirstOrDefault();
                            if (maMatch is not null)
                            {
                                var maLoc = MoroccoCityCatalog.ToLocationProfile(maMatch);
                                if (!results.Any(r => r.IsMoroccoOfficial && r.HabousCode == maLoc.HabousCode))
                                    results.Add(maLoc);
                                continue;
                            }
                        }

                        var method = WorldCityPresets.RecommendMethodForCountry(countryCode, country);
                        int estUtcOffsetMin = (int)Math.Round(lon / 15.0) * 60;

                        if (!results.Any(r => Math.Abs(r.Latitude - lat) < 0.08 && Math.Abs(r.Longitude - lon) < 0.08))
                        {
                            results.Add(new LocationProfile
                            {
                                IsMoroccoOfficial = false,
                                CityName = name,
                                CityNameAr = name,
                                CountryName = country,
                                Latitude = lat,
                                Longitude = lon,
                                UtcOffsetMinutes = estUtcOffsetMin,
                                Method = method,
                                AsrSchool = AsrJuristicSchool.Standard
                            });
                        }
                    }
                }
            }
        }
        catch
        {
            // Offline graceful fallback: presets already populated
        }

        return results;
    }
}
