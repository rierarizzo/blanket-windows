using Blanket.Core.Models;
using Blanket.Core.Services;
using Blanket.ViewModels;

namespace Blanket.Tests;

[TestClass]
public sealed class MainViewModelTests
{
    [TestMethod]
    public void EnablingFirstSound_StartsPlayback()
    {
        var audio = new FakeAudioService();
        using var viewModel = new MainViewModel(audio, new MemoryStateStore());

        viewModel.Sounds[0].IsEnabled = true;

        Assert.AreEqual(1, audio.PlayCount);
        Assert.IsTrue(viewModel.IsPlaying);
    }

    [TestMethod]
    public void DisablingLastSound_StopsPlayback()
    {
        var audio = new FakeAudioService();
        using var viewModel = new MainViewModel(audio, new MemoryStateStore());
        viewModel.Sounds[0].IsEnabled = true;

        viewModel.Sounds[0].IsEnabled = false;

        Assert.AreEqual(1, audio.PauseCount);
        Assert.IsFalse(viewModel.IsPlaying);
    }

    [TestMethod]
    public void PlaybackStopped_ResetsStateAndReportsTheError()
    {
        var audio = new FakeAudioService();
        using var viewModel = new MainViewModel(audio, new MemoryStateStore());
        viewModel.Sounds[0].IsEnabled = true;

        audio.Stop(new InvalidOperationException("Device removed"));

        Assert.IsFalse(viewModel.IsPlaying);
        Assert.IsTrue(viewModel.HasError);
    }

    private sealed class FakeAudioService : IAudioService
    {
        public event EventHandler<Exception?>? PlaybackStopped;

        public int PlayCount { get; private set; }

        public int PauseCount { get; private set; }

        public void SetMasterVolume(double volume)
        {
        }

        public void SetSoundVolume(string soundId, double volume)
        {
        }

        public void SetSoundEnabled(string soundId, bool enabled)
        {
        }

        public void Play() => PlayCount++;

        public void Pause() => PauseCount++;

        public void Stop(Exception? exception) => PlaybackStopped?.Invoke(this, exception);

        public void Dispose()
        {
        }
    }

    private sealed class MemoryStateStore : IStateStore
    {
        private AppState _state = new();

        public AppState Load() => _state;

        public void Save(AppState state) => _state = state;
    }
}
