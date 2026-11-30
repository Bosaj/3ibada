using Ibada.Core.Catalog;
using Ibada.Core.Models;
using Xunit;

namespace Ibada.Tests;

public class CatalogTests
{
    [Fact]
    public void MoroccoCatalog_ContainsAll190OfficialHabousCities()
    {
        var cities = MoroccoCityCatalog.All;
        Assert.Equal(190, cities.Count);
        Assert.Contains(cities, c => c.HabousCode == 1 && c.NameAr == "الرباط");
        Assert.Contains(cities, c => c.HabousCode == 58 && c.NameAr == "الدار البيضاء");
        Assert.Contains(cities, c => c.HabousCode == 104 && c.NameAr == "مراكش");
        Assert.Contains(cities, c => c.HabousCode == 165 && c.NameAr == "الداخلة");
    }

    [Theory]
    [InlineData("Casablanca", 58)]
    [InlineData("casa", 58)]
    [InlineData("الدار البيضاء", 58)]
    [InlineData("الدارالبيضاء", 58)]
    [InlineData("Rabat", 1)]
    [InlineData("الرباط", 1)]
    [InlineData("Fes", 81)]
    [InlineData("Fès", 81)]
    [InlineData("فاس", 81)]
    [InlineData("Laayoune", 156)]
    [InlineData("العيون", 156)]
    [InlineData("Chefchaouen", 18)]
    [InlineData("شفشاون", 18)]
    public void SearchMoroccoCities_MatchesArabicFrenchAndNormalizedQueries(string query, int expectedCode)
    {
        var results = MoroccoCityCatalog.Search(query);
        Assert.NotEmpty(results);
        Assert.Equal(expectedCode, results[0].HabousCode);
    }

    [Fact]
    public void ResolveLegacyHabousAlias_MapsCode303To94Tahla()
    {
        var resolved = MoroccoCityCatalog.GetByCode(303);
        Assert.NotNull(resolved);
        Assert.Equal(94, resolved!.HabousCode);
    }

    [Fact]
    public void WorldPresets_ContainMajorGlobalCitiesWithValidCoordinates()
    {
        var presets = WorldCityPresets.All;
        Assert.Contains(presets, c => c.CityName == "Makkah" && c.Method == CalculationMethodKind.UmmAlQura);
        Assert.Contains(presets, c => c.CityName == "Paris");
        Assert.Contains(presets, c => c.CityName == "Istanbul");
        Assert.All(presets, c =>
        {
            Assert.InRange(c.Latitude, -90, 90);
            Assert.InRange(c.Longitude, -180, 180);
        });
    }
}
