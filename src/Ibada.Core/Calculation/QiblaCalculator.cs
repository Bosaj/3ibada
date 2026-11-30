using Ibada.Core.Models;

namespace Ibada.Core.Calculation;

public static class QiblaCalculator
{
    private const double KaabaLat = 21.422487;
    private const double KaabaLon = 39.826206;
    private const double EarthRadiusKm = 6371.0088;

    private static readonly string[] Directions =
    [
        "N", "NNE", "NE", "ENE", "E", "ESE", "SE", "SSE",
        "S", "SSW", "SW", "WSW", "W", "WNW", "NW", "NNW"
    ];

    public static QiblaInfo Compute(double latitude, double longitude)
    {
        double phi1 = DegToRad(latitude);
        double phi2 = DegToRad(KaabaLat);
        double deltaLambda = DegToRad(KaabaLon - longitude);

        double y = Math.Sin(deltaLambda);
        double x = Math.Cos(phi1) * Math.Tan(phi2) - Math.Sin(phi1) * Math.Cos(deltaLambda);

        double bearing = (RadToDeg(Math.Atan2(y, x)) + 360.0) % 360.0;

        // Haversine Great-Circle distance
        double dPhi = phi2 - phi1;
        double a = Math.Pow(Math.Sin(dPhi / 2.0), 2) +
                   Math.Cos(phi1) * Math.Cos(phi2) * Math.Pow(Math.Sin(deltaLambda / 2.0), 2);
        double c = 2.0 * Math.Atan2(Math.Sqrt(a), Math.Sqrt(Math.Max(0.0, 1.0 - a)));
        double distanceKm = EarthRadiusKm * c;

        int dirIdx = (int)Math.Round(bearing / 22.5) % 16;
        return new QiblaInfo(Math.Round(bearing, 1), Math.Round(distanceKm, 0), Directions[dirIdx]);
    }

    private static double DegToRad(double deg) => deg * Math.PI / 180.0;
    private static double RadToDeg(double rad) => rad * 180.0 / Math.PI;
}
