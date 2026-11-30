using Ibada.Core.Models;
using Ibada.Core.Providers;
using Xunit;

namespace Ibada.Tests;

public class HabousParserTests
{
    private const string SampleHabousJs = """
        (window.HORAIRES_MOIS=window.HORAIRES_MOIS||[]).push({"annee":2026,"mois":11,"fuseau":"GMT","cols":["Fajr","Chorouq","Dhuhr","Asr","Maghrib","Ishae"],"villes":[
          {"c":1,"n":"الرباط","h":[["05:17","06:44","12:16","15:12","17:39","18:54"],["05:18","06:45","12:16","15:11","17:38","18:54"]]},
          {"c":58,"n":"الدار البيضاء","h":[["05:20","06:47","12:19","15:16","17:43","18:57"],["05:21","06:48","12:19","15:15","17:42","18:57"]]}
        ]});
        """;

    private const string SampleHijriJs = """
        /* Correspondances hégire */
        window.HIJRI = {
          noms: ['محرم', 'صفر', 'ربيع الأول', 'ربيع الآخر', 'جمادى الأولى', 'جمادى الآخرة', 'رجب', 'شعبان', 'رمضان', 'شوال', 'ذي القعدة', 'ذي الحجة'],
          mois: [
            { debut: '2026-10-13', mois: 5, annee: 1448, duree: 29 },
            { debut: '2026-11-11', mois: 6, annee: 1448, duree: null }
          ]
        };
        """;

    [Fact]
    public void ParseMonthlyJs_ExtractsExactOfficialTimingsForCity()
    {
        var days = HabousProvider.ParseMonthlyScheduleJs(SampleHabousJs, habousCode: 58, hijriJs: SampleHijriJs);
        Assert.Equal(2, days.Count);

        var nov1 = days[0];
        Assert.Equal(new DateOnly(2026, 11, 1), nov1.Date);
        Assert.Equal(new TimeOnly(5, 20), nov1.Fajr);
        Assert.Equal(new TimeOnly(6, 47), nov1.Chorouq);
        Assert.Equal(new TimeOnly(12, 19), nov1.Dhuhr);
        Assert.Equal(new TimeOnly(15, 16), nov1.Asr);
        Assert.Equal(new TimeOnly(17, 43), nov1.Maghrib);
        Assert.Equal(new TimeOnly(18, 57), nov1.Isha);
        Assert.Equal(ScheduleDataSource.OfficialMoroccoHabous, nov1.Source);
    }

    [Fact]
    public void ParseHijriJs_ComputesOfficialMoroccanMoonSightingDateAndMouraqaba30thDay()
    {
        var announcements = HabousProvider.ParseHijriAnnouncementsJs(SampleHijriJs);
        Assert.Equal(2, announcements.Count);

        // Nov 11, 2026 = 1 Jumada Al-Akhira 1448
        var nov11 = HabousProvider.ResolveMoroccanHijri(new DateOnly(2026, 11, 11), announcements);
        Assert.NotNull(nov11);
        Assert.Equal(1, nov11!.Day);
        Assert.Equal(6, nov11.Month);
        Assert.Equal(1448, nov11.Year);
        Assert.False(nov11.IsUncertain30th);

        // Dec 10, 2026 = 30th day of open-ended month (duree: null) -> uncertain moon sighting night
        var dec10 = HabousProvider.ResolveMoroccanHijri(new DateOnly(2026, 12, 10), announcements);
        Assert.NotNull(dec10);
        Assert.Equal(30, dec10!.Day);
        Assert.True(dec10.IsUncertain30th);
    }
}
