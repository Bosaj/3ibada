using Ibada.Core.Models;
using Ibada.Core.Providers;
using Ibada.Core.Services;
using Xunit;

namespace Ibada.Tests;

public class PrayerScheduleServiceTests
{
    private const string SampleAlAdhanJson = """
        {
          "code": 200,
          "status": "OK",
          "data": [
            {
              "timings": {
                "Fajr": "06:12 (CET)",
                "Sunrise": "08:05 (CET)",
                "Dhuhr": "12:48 (CET)",
                "Asr": "14:46 (CET)",
                "Sunset": "16:59 (CET)",
                "Maghrib": "16:59 (CET)",
                "Isha": "18:36 (CET)"
              },
              "date": {
                "gregorian": { "date": "01-12-2026", "day": "01", "month": { "number": 12 }, "year": "2026" },
                "hijri": {
                  "day": "20",
                  "month": { "number": 6, "en": "Jumādā al-ākhirah", "ar": "جمادى الآخرة" },
                  "year": "1448"
                }
              }
            }
          ]
        }
        """;

    [Fact]
    public void ParseAlAdhanCalendarJson_StripsTimezoneSuffixAndExtractsTimingsAndHijri()
    {
        var days = AlAdhanProvider.ParseCalendarResponse(SampleAlAdhanJson);
        Assert.Single(days);

        var dec1 = days[0];
        Assert.Equal(new DateOnly(2026, 12, 1), dec1.Date);
        Assert.Equal(new TimeOnly(6, 12), dec1.Fajr);
        Assert.Equal(new TimeOnly(8, 5), dec1.Chorouq);
        Assert.Equal(new TimeOnly(12, 48), dec1.Dhuhr);
        Assert.Equal(new TimeOnly(14, 46), dec1.Asr);
        Assert.Equal(new TimeOnly(16, 59), dec1.Maghrib);
        Assert.Equal(new TimeOnly(18, 36), dec1.Isha);
        Assert.Equal(20, dec1.Hijri.Day);
        Assert.Equal(6, dec1.Hijri.Month);
        Assert.Equal(1448, dec1.Hijri.Year);
        Assert.Equal(ScheduleDataSource.AlAdhanGlobalApi, dec1.Source);
    }

    [Fact]
    public async Task ScheduleService_WhenOfflineOrRemoteUnavailable_FallsBackToAstronomicalEngine()
    {
        var tempCacheDir = Path.Combine(Path.GetTempPath(), "ibada_test_" + Guid.NewGuid().ToString("N"));
        try
        {
            using var offlineHttp = new HttpClient(new AlwaysOfflineHandler());
            var service = new PrayerScheduleService(offlineHttp, tempCacheDir);

            var loc = new LocationProfile
            {
                IsMoroccoOfficial = true,
                HabousCode = 58,
                CityName = "Casablanca",
                CountryName = "Morocco",
                Latitude = 33.5731,
                Longitude = -7.5898,
                UtcOffsetMinutes = 0,
                Method = CalculationMethodKind.MoroccoHabous,
                MinuteOffsets = new PrayerMinuteOffsets(Fajr: 2, Chorouq: 0, Dhuhr: 1, Asr: 0, Maghrib: 3, Isha: 0)
            };

            var month = await service.GetMonthScheduleAsync(loc, 2026, 12);
            Assert.Equal(31, month.Count);
            Assert.All(month, d => Assert.Equal(ScheduleDataSource.OfflineAstronomical, d.Source));
        }
        finally
        {
            if (Directory.Exists(tempCacheDir))
                Directory.Delete(tempCacheDir, recursive: true);
        }
    }

    private sealed class AlwaysOfflineHandler : HttpMessageHandler
    {
        protected override Task<HttpResponseMessage> SendAsync(HttpRequestMessage request, CancellationToken cancellationToken)
            => throw new HttpRequestException("Simulated offline network");
    }
}
