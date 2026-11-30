using System.Globalization;
using Ibada.Core.Models;

namespace Ibada.Core.Calculation;

public static class HijriCalendarHelper
{
    public static readonly string[] MonthNamesAr =
    [
        "محرم", "صفر", "ربيع الأول", "ربيع الآخر",
        "جمادى الأولى", "جمادى الآخرة", "رجب", "شعبان",
        "رمضان", "شوال", "ذي القعدة", "ذي الحجة"
    ];

    public static readonly string[] MonthNamesLatn =
    [
        "Muharram", "Safar", "Rabi' Al-Awwal", "Rabi' Al-Akhir",
        "Jumada Al-Ula", "Jumada Al-Akhira", "Rajab", "Sha'ban",
        "Ramadan", "Shawwal", "Dhu Al-Qi'dah", "Dhu Al-Hijjah"
    ];

    public static HijriDateInfo FromGregorian(DateOnly date, int dayAdjustment = 0)
    {
        var adjusted = date.AddDays(dayAdjustment).ToDateTime(new TimeOnly(12, 0));
        try
        {
            var cal = new UmAlQuraCalendar();
            var day = cal.GetDayOfMonth(adjusted);
            var month = cal.GetMonth(adjusted);
            var year = cal.GetYear(adjusted);
            return Create(day, month, year);
        }
        catch
        {
            var cal = new HijriCalendar();
            var day = cal.GetDayOfMonth(adjusted);
            var month = cal.GetMonth(adjusted);
            var year = cal.GetYear(adjusted);
            return Create(day, month, year);
        }
    }

    public static HijriDateInfo Create(int day, int month, int year, bool isUncertain30th = false)
    {
        int idx = Math.Clamp(month - 1, 0, 11);
        return new HijriDateInfo(
            day,
            month,
            year,
            MonthNamesAr[idx],
            MonthNamesLatn[idx],
            isUncertain30th);
    }
}
