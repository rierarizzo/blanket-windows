using Blanket.Core.Audio;
using Blanket.Core.Models;
using NAudio.Vorbis;
using NAudio.Wave;
using NAudio.Wave.SampleProviders;

namespace Blanket.Core.Services;

public sealed class AudioService : IAudioService
{
    private static readonly WaveFormat MixFormat = WaveFormat.CreateIeeeFloatWaveFormat(44100, 2);

    private readonly Dictionary<string, SoundDefinition> _definitions;
    private readonly Dictionary<string, SoundChannel> _channels = [];
    private readonly Dictionary<string, float> _soundVolumes = [];
    private readonly string _soundsDirectory;
    private readonly MixingSampleProvider _mixer;
    private readonly SmoothedVolumeSampleProvider _masterVolume;
    private WasapiPlayer? _player;
    private bool _disposed;

    public AudioService(IEnumerable<SoundDefinition> sounds, string soundsDirectory)
    {
        ArgumentNullException.ThrowIfNull(sounds);
        ArgumentException.ThrowIfNullOrWhiteSpace(soundsDirectory);

        _soundsDirectory = soundsDirectory;
        _definitions = sounds.ToDictionary(sound => sound.Id);
        _soundVolumes = _definitions.Keys.ToDictionary(id => id, _ => 0.5f);

        _mixer = new MixingSampleProvider(MixFormat) { ReadFully = true };
        _masterVolume = new SmoothedVolumeSampleProvider(_mixer, 0.7f);
    }

    public event EventHandler<Exception?>? PlaybackStopped;

    public void SetMasterVolume(double volume)
    {
        _masterVolume.Volume = (float)Math.Clamp(volume, 0, 1);
    }

    public void SetSoundVolume(string soundId, double volume)
    {
        ObjectDisposedException.ThrowIf(_disposed, this);
        EnsureDefinition(soundId);

        var clamped = (float)Math.Clamp(volume, 0, 1);
        _soundVolumes[soundId] = clamped;

        if (_channels.TryGetValue(soundId, out var channel) && channel.Enabled)
        {
            channel.Volume.Volume = clamped;
        }
    }

    public void SetSoundEnabled(string soundId, bool enabled)
    {
        ObjectDisposedException.ThrowIf(_disposed, this);
        EnsureDefinition(soundId);

        if (enabled)
        {
            var channel = GetOrCreateChannel(soundId);
            channel.Enabled = true;
            channel.Volume.Volume = _soundVolumes[soundId];
        }
        else if (_channels.TryGetValue(soundId, out var channel))
        {
            channel.Enabled = false;
            channel.Volume.Volume = 0;
        }
    }

    public void Play()
    {
        ObjectDisposedException.ThrowIf(_disposed, this);
        if (!_channels.Values.Any(channel => channel.Enabled))
        {
            return;
        }

        EnsurePlayer();
        _player!.Play();
    }

    public void Pause() => _player?.Pause();

    public void Dispose()
    {
        if (_disposed)
        {
            return;
        }

        _disposed = true;
        if (_player is not null)
        {
            _player.PlaybackStopped -= OnPlayerPlaybackStopped;
            _player.Dispose();
            _player = null;
        }

        foreach (var channel in _channels.Values)
        {
            channel.Dispose();
        }

        _channels.Clear();
    }

    private SoundChannel GetOrCreateChannel(string soundId)
    {
        if (_channels.TryGetValue(soundId, out var existing))
        {
            return existing;
        }

        var definition = _definitions[soundId];
        var reader = new VorbisWaveReader(Path.Combine(_soundsDirectory, definition.FileName));

        if (reader.WaveFormat.Channels != MixFormat.Channels)
        {
            reader.Dispose();
            throw new InvalidOperationException(
                $"'{definition.Title}' must be stereo.");
        }

        var looping = new LoopingSampleProvider(reader, () => reader.Position = 0);
        ISampleProvider samples = looping;
        if (reader.WaveFormat.SampleRate != MixFormat.SampleRate)
        {
            samples = new WdlResamplingSampleProvider(looping, MixFormat.SampleRate);
        }

        var volume = new SmoothedVolumeSampleProvider(samples, 0);
        _mixer.AddMixerInput(volume);

        var channel = new SoundChannel(reader, volume);
        _channels.Add(soundId, channel);
        return channel;
    }

    private void EnsurePlayer()
    {
        if (_player is not null)
        {
            return;
        }

        var player = new WasapiPlayerBuilder()
            .WithSharedMode()
            .WithLatency(200)
            .Build();

        try
        {
            player.Init(_masterVolume.ToWaveProvider());
        }
        catch
        {
            // A player that failed to initialize must not be cached, or every retry fails too.
            player.Dispose();
            throw;
        }

        player.PlaybackStopped += OnPlayerPlaybackStopped;
        _player = player;
    }

    private void OnPlayerPlaybackStopped(object? sender, StoppedEventArgs args)
    {
        if (sender is not WasapiPlayer player)
        {
            return;
        }

        player.PlaybackStopped -= OnPlayerPlaybackStopped;
        if (ReferenceEquals(_player, player))
        {
            _player = null;
        }

        // The play thread has already left its loop; dispose off the UI thread so the window stays responsive.
        _ = Task.Run(player.Dispose);
        PlaybackStopped?.Invoke(this, args.Exception);
    }

    private void EnsureDefinition(string soundId)
    {
        if (!_definitions.ContainsKey(soundId))
        {
            throw new ArgumentException($"Unknown sound '{soundId}'.", nameof(soundId));
        }
    }

    private sealed class SoundChannel(VorbisWaveReader reader, SmoothedVolumeSampleProvider volume) : IDisposable
    {
        public bool Enabled { get; set; }

        public SmoothedVolumeSampleProvider Volume { get; } = volume;

        public void Dispose() => reader.Dispose();
    }
}
