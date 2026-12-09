namespace Blanket.Core.Services;

public interface IAudioService : IDisposable
{
    event EventHandler<Exception?>? PlaybackStopped;

    void SetMasterVolume(double volume);

    void SetSoundVolume(string soundId, double volume);

    void SetSoundEnabled(string soundId, bool enabled);

    void Play();

    void Pause();
}
