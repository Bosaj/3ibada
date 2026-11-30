using Ibada.Core.Models;

namespace Ibada.Core.Catalog;

public static class WorldCityPresets
{
    public static IReadOnlyList<LocationProfile> All { get; } =
    [
        new() { IsMoroccoOfficial = false, CityName = "Makkah", CityNameAr = "مكة المكرمة", CountryName = "Saudi Arabia", Latitude = 21.4225, Longitude = 39.8262, UtcOffsetMinutes = 180, Method = CalculationMethodKind.UmmAlQura },
        new() { IsMoroccoOfficial = false, CityName = "Madinah", CityNameAr = "المدينة المنورة", CountryName = "Saudi Arabia", Latitude = 24.4672, Longitude = 39.6111, UtcOffsetMinutes = 180, Method = CalculationMethodKind.UmmAlQura },
        new() { IsMoroccoOfficial = false, CityName = "Al-Quds (Jerusalem)", CityNameAr = "القدس", CountryName = "Palestine", Latitude = 31.7780, Longitude = 35.2354, UtcOffsetMinutes = 120, Method = CalculationMethodKind.MuslimWorldLeague },
        new() { IsMoroccoOfficial = false, CityName = "Paris", CityNameAr = "باريس", CountryName = "France", Latitude = 48.8566, Longitude = 2.3522, UtcOffsetMinutes = 60, Method = CalculationMethodKind.UoifFrance },
        new() { IsMoroccoOfficial = false, CityName = "London", CityNameAr = "لندن", CountryName = "United Kingdom", Latitude = 51.5074, Longitude = -0.1278, UtcOffsetMinutes = 0, Method = CalculationMethodKind.MoonsightingCommittee },
        new() { IsMoroccoOfficial = false, CityName = "Madrid", CityNameAr = "مدريد", CountryName = "Spain", Latitude = 40.4168, Longitude = -3.7038, UtcOffsetMinutes = 60, Method = CalculationMethodKind.MuslimWorldLeague },
        new() { IsMoroccoOfficial = false, CityName = "Brussels", CityNameAr = "بروكسل", CountryName = "Belgium", Latitude = 50.8503, Longitude = 4.3517, UtcOffsetMinutes = 60, Method = CalculationMethodKind.MuslimWorldLeague },
        new() { IsMoroccoOfficial = false, CityName = "Amsterdam", CityNameAr = "أمستردام", CountryName = "Netherlands", Latitude = 52.3676, Longitude = 4.9041, UtcOffsetMinutes = 60, Method = CalculationMethodKind.MuslimWorldLeague },
        new() { IsMoroccoOfficial = false, CityName = "Berlin", CityNameAr = "برلين", CountryName = "Germany", Latitude = 52.5200, Longitude = 13.4050, UtcOffsetMinutes = 60, Method = CalculationMethodKind.MuslimWorldLeague },
        new() { IsMoroccoOfficial = false, CityName = "Istanbul", CityNameAr = "إسطنبول", CountryName = "Turkey", Latitude = 41.0082, Longitude = 28.9784, UtcOffsetMinutes = 180, Method = CalculationMethodKind.DiyanetTurkey },
        new() { IsMoroccoOfficial = false, CityName = "Cairo", CityNameAr = "القاهرة", CountryName = "Egypt", Latitude = 30.0444, Longitude = 31.2357, UtcOffsetMinutes = 120, Method = CalculationMethodKind.Egyptian },
        new() { IsMoroccoOfficial = false, CityName = "Dubai", CityNameAr = "دبي", CountryName = "United Arab Emirates", Latitude = 25.2048, Longitude = 55.2708, UtcOffsetMinutes = 240, Method = CalculationMethodKind.Dubai },
        new() { IsMoroccoOfficial = false, CityName = "Doha", CityNameAr = "الدوحة", CountryName = "Qatar", Latitude = 25.2854, Longitude = 51.5310, UtcOffsetMinutes = 180, Method = CalculationMethodKind.Qatar },
        new() { IsMoroccoOfficial = false, CityName = "Algiers", CityNameAr = "الجزائر", CountryName = "Algeria", Latitude = 36.7538, Longitude = 3.0588, UtcOffsetMinutes = 60, Method = CalculationMethodKind.MuslimWorldLeague },
        new() { IsMoroccoOfficial = false, CityName = "Tunis", CityNameAr = "تونس", CountryName = "Tunisia", Latitude = 36.8065, Longitude = 10.1815, UtcOffsetMinutes = 60, Method = CalculationMethodKind.MuslimWorldLeague },
        new() { IsMoroccoOfficial = false, CityName = "New York", CityNameAr = "نيويورك", CountryName = "United States", Latitude = 40.7128, Longitude = -74.0060, UtcOffsetMinutes = -300, Method = CalculationMethodKind.Isna },
        new() { IsMoroccoOfficial = false, CityName = "Montreal", CityNameAr = "مونتريال", CountryName = "Canada", Latitude = 45.5017, Longitude = -73.5673, UtcOffsetMinutes = -300, Method = CalculationMethodKind.Isna },
        new() { IsMoroccoOfficial = false, CityName = "Kuala Lumpur", CityNameAr = "كوالالمبور", CountryName = "Malaysia", Latitude = 3.1390, Longitude = 101.6869, UtcOffsetMinutes = 480, Method = CalculationMethodKind.SingaporeMuis },
        new() { IsMoroccoOfficial = false, CityName = "Jakarta", CityNameAr = "جاكرتا", CountryName = "Indonesia", Latitude = -6.2088, Longitude = 106.8456, UtcOffsetMinutes = 420, Method = CalculationMethodKind.SingaporeMuis },
        new() { IsMoroccoOfficial = false, CityName = "Tokyo", CityNameAr = "طوكيو", CountryName = "Japan", Latitude = 35.6762, Longitude = 139.6503, UtcOffsetMinutes = 540, Method = CalculationMethodKind.MuslimWorldLeague }
    ];

    public static CalculationMethodKind RecommendMethodForCountry(string? countryCode, string? countryName)
    {
        var cc = countryCode?.Trim().ToUpperInvariant() ?? "";
        var name = countryName?.Trim().ToLowerInvariant() ?? "";

        if (cc == "MA" || name.Contains("morocco") || name.Contains("maroc")) return CalculationMethodKind.MoroccoHabous;
        if (cc is "US" or "CA") return CalculationMethodKind.Isna;
        if (cc == "SA" || name.Contains("saudi")) return CalculationMethodKind.UmmAlQura;
        if (cc == "FR" || name.Contains("france")) return CalculationMethodKind.UoifFrance;
        if (cc == "TR" || name.Contains("turk")) return CalculationMethodKind.DiyanetTurkey;
        if (cc == "EG" || name.Contains("egypt")) return CalculationMethodKind.Egyptian;
        if (cc == "AE" || name.Contains("emirates")) return CalculationMethodKind.Dubai;
        if (cc == "QA" || name.Contains("qatar")) return CalculationMethodKind.Qatar;
        if (cc == "KW" || name.Contains("kuwait")) return CalculationMethodKind.Kuwait;
        if (cc is "PK" or "IN" or "BD") return CalculationMethodKind.Karachi;
        if (cc is "SG" or "MY" or "ID") return CalculationMethodKind.SingaporeMuis;
        if (cc == "GB" || name.Contains("united kingdom")) return CalculationMethodKind.MoonsightingCommittee;

        return CalculationMethodKind.MuslimWorldLeague;
    }
}
