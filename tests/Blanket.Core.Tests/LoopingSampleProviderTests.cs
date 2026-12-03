using Blanket.Core.Audio;
using NAudio.Wave;

namespace Blanket.Core.Tests;

[TestClass]
public sealed class LoopingSampleProviderTests
{
    [TestMethod]
    public void Read_FillsTheBufferAcrossLoopBoundaries()
    {
        var source = new SequenceSampleProvider(Enumerable.Range(0, 100).Select(value => (float)value).ToArray());
        var provider = new LoopingSampleProvider(source, source.Rewind);

        var buffer = new float[350];
        var read = provider.Read(buffer);

        Assert.AreEqual(buffer.Length, read);
        Assert.AreEqual(3, source.RewindCount);

        for (var index = 0; index < buffer.Length; index++)
        {
            Assert.AreEqual((float)(index % 100), buffer[index], $"Sample {index}");
        }
    }

    private sealed class SequenceSampleProvider(float[] samples) : ISampleProvider
    {
        private int _position;

        public WaveFormat WaveFormat { get; } = WaveFormat.CreateIeeeFloatWaveFormat(44100, 1);

        public int RewindCount { get; private set; }

        public int Read(Span<float> buffer)
        {
            var count = Math.Min(buffer.Length, samples.Length - _position);
            samples.AsSpan(_position, count).CopyTo(buffer);
            _position += count;
            return count;
        }

        public void Rewind()
        {
            _position = 0;
            RewindCount++;
        }
    }
}
