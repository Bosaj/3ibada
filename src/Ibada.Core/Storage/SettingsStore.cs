using System.Text.Json;
using Ibada.Core.Models;

namespace Ibada.Core.Storage;

public sealed class SettingsStore
{
    private readonly string _settingsPath;

    private static readonly JsonSerializerOptions JsonOpts = new()
    {
        WriteIndented = true
    };

    public SettingsStore(string? customDirectory = null)
    {
        var dir = customDirectory ?? Path.Combine(
            Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
            "3ibada");
        Directory.CreateDirectory(dir);
        _settingsPath = Path.Combine(dir, "settings.json");
    }

    public string SettingsDirectory => Path.GetDirectoryName(_settingsPath)!;

    public AppSettings Load()
    {
        try
        {
            if (File.Exists(_settingsPath))
            {
                var json = File.ReadAllText(_settingsPath);
                var loaded = JsonSerializer.Deserialize<AppSettings>(json, JsonOpts);
                if (loaded is not null)
                    return loaded;
            }
        }
        catch
        {
            // Fall through to defaults
        }

        return new AppSettings();
    }

    public void Save(AppSettings settings)
    {
        try
        {
            var json = JsonSerializer.Serialize(settings, JsonOpts);
            File.WriteAllText(_settingsPath, json);
        }
        catch
        {
            // Ignore transient IO locks
        }
    }
}
