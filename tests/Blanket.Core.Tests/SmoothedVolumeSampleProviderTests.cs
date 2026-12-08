using Blanket.Core.Audio;
using NAudio.Wave;

namespace Blanket.Core.Tests;

[TestClass]
public sealed class SmoothedVolumeSampleProviderTests
{
    [TestMethod]
    public void Read_RampsTheGainByOneStepPerFrame()
    {
        // 1000 Hz and a 10 ms fade give a step of 0.1 per frame.
        var source = new ConstantSampleProvider(1f);
        var provider = new SmoothedVolumeSampleProvider(source, 0, fadeMilliseconds: 10)
        {
            Volume = 1
        };

        var buffer = new float[20];
        Assert.AreEqual(buffer.Length, provider.Read(buffer));

        Assert.AreEqual(0.1f, buffer[0], 1e-6);
        Assert.AreEqual(1f, buffer[9], 1e-6);
        Assert.AreEqual(1f, buffer[19], 1e-6);

        provider.Volume = 0;
        Assert.AreEqual(buffer.Length, provider.Read(buffer));
        Assert.AreEqual(0.9f, buffer[0], 1e-6);
        Assert.AreEqual(0f, buffer[19], 1e-6);
    }

    [TestMethod]
    public void Read_WhenSilent_ReturnsSilenceWithoutReadingTheSource()
    {
        var source = new ConstantSampleProvider(1f);
        var provider = new SmoothedVolumeSampleProvider(source, 0);

        var buffer = new float[10];
        Assert.AreEqual(buffer.Length, provider.Read(buffer));
        Assert.AreEqual(0, source.ReadCount);
        Assert.IsTrue(buffer.All(sample => sample == 0f));
    }

    private sealed class ConstantSampleProvider(float value) : ISampleProvider
    {
        public WaveFormat WaveFormat { get; } = WaveFormat.CreateIeeeFloatWaveFormat(1000, 1);

        public int ReadCount { get; private set; }

        public int Read(Span<float> buffer)
        {
            ReadCount++;
            buffer.Fill(value);
            return buffer.Length;
        }
    }
}
