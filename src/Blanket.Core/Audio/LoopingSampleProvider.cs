using NAudio.Wave;

namespace Blanket.Core.Audio;

public sealed class LoopingSampleProvider(ISampleProvider source, Action rewind) : ISampleProvider
{
    private readonly ISampleProvider _source = source ?? throw new ArgumentNullException(nameof(source));
    private readonly Action _rewind = rewind ?? throw new ArgumentNullException(nameof(rewind));

    public WaveFormat WaveFormat => _source.WaveFormat;

    public int Read(Span<float> buffer)
    {
        var totalRead = 0;

        while (totalRead < buffer.Length)
        {
            var read = _source.Read(buffer[totalRead..]);
            if (read == 0)
            {
                _rewind();
                read = _source.Read(buffer[totalRead..]);
                if (read == 0)
                {
                    break;
                }
            }

            totalRead += read;
        }

        return totalRead;
    }
}
