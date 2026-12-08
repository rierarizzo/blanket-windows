using NAudio.Wave;

namespace Blanket.Core.Audio;

public sealed class SmoothedVolumeSampleProvider : ISampleProvider
{
    private readonly ISampleProvider _source;
    private readonly float _stepPerFrame;
    private float _gain;
    private float _targetVolume;

    public SmoothedVolumeSampleProvider(ISampleProvider source, float initialVolume, int fadeMilliseconds = 30)
    {
        _source = source ?? throw new ArgumentNullException(nameof(source));
        ArgumentOutOfRangeException.ThrowIfNegativeOrZero(fadeMilliseconds);

        _gain = Math.Clamp(initialVolume, 0f, 1f);
        _targetVolume = _gain;
        _stepPerFrame = 1f / (source.WaveFormat.SampleRate * fadeMilliseconds / 1000f);
    }

    public WaveFormat WaveFormat => _source.WaveFormat;

    public float Volume
    {
        get => Volatile.Read(ref _targetVolume);
        set => Volatile.Write(ref _targetVolume, Math.Clamp(value, 0f, 1f));
    }

    public int Read(Span<float> buffer)
    {
        // A channel that is silent keeps its mixer input, so skip the decode to save the CPU.
        // Playback resumes where it stopped, which looping ambience does not mind.
        var target = Volatile.Read(ref _targetVolume);
        if (_gain == 0 && target == 0)
        {
            buffer.Clear();
            return buffer.Length;
        }

        var read = _source.Read(buffer);
        if (read == 0)
        {
            return 0;
        }

        var channels = WaveFormat.Channels;
        var gain = _gain;

        for (var frame = 0; frame + channels <= read; frame += channels)
        {
            gain = gain < target
                ? Math.Min(target, gain + _stepPerFrame)
                : Math.Max(target, gain - _stepPerFrame);

            for (var channel = 0; channel < channels; channel++)
            {
                buffer[frame + channel] *= gain;
            }
        }

        _gain = gain;
        return read;
    }
}
