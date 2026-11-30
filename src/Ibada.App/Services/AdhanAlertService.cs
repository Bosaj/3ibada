using System.IO;
using System.Media;
using System.Windows.Media;
using Ibada.Core.Models;

namespace Ibada.App.Services;

public sealed class AdhanAlertService
{
    private MediaPlayer? _mediaPlayer;

    public void PlayAlertSound(AdhanSoundMode mode, string? customFilePath = null)
    {
        if (mode == AdhanSoundMode.SilentNotification)
            return;

        if (mode == AdhanSoundMode.CustomAudioFile && !string.IsNullOrWhiteSpace(customFilePath) && File.Exists(customFilePath))
        {
            try
            {
                _mediaPlayer?.Close();
                _mediaPlayer = new MediaPlayer();
                _mediaPlayer.Open(new Uri(customFilePath, UriKind.Absolute));
                _mediaPlayer.Volume = 0.85;
                _mediaPlayer.Play();
                return;
            }
            catch
            {
                // Fall back to synthesized Moroccan tone
            }
        }

        Task.Run(() =>
        {
            try
            {
                using var wavStream = SynthesizeWarmSalatChimeWav(
                    melodic: mode == AdhanSoundMode.MoroccanMelodicTone);
                using var player = new SoundPlayer(wavStream);
                player.PlaySync();
            }
            catch
            {
                // Ignore audio device absence
            }
        });
    }

    public void StopSound()
    {
        try
        {
            _mediaPlayer?.Stop();
            _mediaPlayer?.Close();
            _mediaPlayer = null;
        }
        catch
        {
            // Ignore
        }
    }

    /// <summary>
    /// Synthesizes a warm, acoustic-bell harmonic progression in Maqam Hijaz / Andalusian intervals
    /// (44.1 kHz, 16-bit mono PCM) with zero external audio bloat.
    /// </summary>
    private static MemoryStream SynthesizeWarmSalatChimeWav(bool melodic)
    {
        const int sampleRate = 44100;
        var notes = melodic
            ? new (double Freq, double DurationSec)[]
            {
                (293.66, 0.55), // D4
                (311.13, 0.45), // Eb4 (Hijaz characteristic interval)
                (369.99, 0.65), // F#4
                (392.00, 0.85), // G4
                (440.00, 1.35)  // A4 warm sustain
            }
            : new (double Freq, double DurationSec)[]
            {
                (440.00, 0.45), // A4
                (554.37, 0.95)  // C#5 gentle bell fifth
            };

        double totalSec = notes.Sum(n => n.DurationSec) + 0.35;
        int totalSamples = (int)(sampleRate * totalSec);
        var buffer = new short[totalSamples];

        int cursor = 0;
        foreach (var (freq, dur) in notes)
        {
            int noteSamples = (int)(sampleRate * dur);
            int renderLen = Math.Min(totalSamples - cursor, (int)(sampleRate * (dur + 0.30)));

            for (int i = 0; i < renderLen; i++)
            {
                double t = (double)i / sampleRate;
                double attack = Math.Min(1.0, t / 0.018);
                double decay = Math.Exp(-2.6 * t / dur);
                double env = attack * decay;

                // Fundamental + soft octave + warm fifth overtone
                double wave = 0.68 * Math.Sin(2.0 * Math.PI * freq * t)
                            + 0.22 * Math.Sin(2.0 * Math.PI * (freq * 2.0) * t)
                            + 0.10 * Math.Sin(2.0 * Math.PI * (freq * 1.498) * t);

                int idx = cursor + i;
                int mixed = buffer[idx] + (int)(wave * env * 11500);
                buffer[idx] = (short)Math.Clamp(mixed, short.MinValue, short.MaxValue);
            }

            cursor += noteSamples;
        }

        var ms = new MemoryStream(44 + totalSamples * 2);
        using var bw = new BinaryWriter(ms, System.Text.Encoding.ASCII, leaveOpen: true);

        int byteRate = sampleRate * 2;
        int dataSize = totalSamples * 2;

        bw.Write("RIFF"u8);
        bw.Write(36 + dataSize);
        bw.Write("WAVE"u8);
        bw.Write("fmt "u8);
        bw.Write(16);
        bw.Write((short)1); // PCM
        bw.Write((short)1); // Mono
        bw.Write(sampleRate);
        bw.Write(byteRate);
        bw.Write((short)2);
        bw.Write((short)16);
        bw.Write("data"u8);
        bw.Write(dataSize);

        foreach (var s in buffer)
            bw.Write(s);

        ms.Position = 0;
        return ms;
    }
}
