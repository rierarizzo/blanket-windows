using Blanket.Core.Models;
using Blanket.Core.Services;
using CommunityToolkit.Mvvm.ComponentModel;

namespace Blanket.ViewModels;

public sealed partial class SoundItemViewModel : ObservableObject
{
    private readonly IAudioService _audio;

    public SoundItemViewModel(
        SoundDefinition definition,
        IAudioService audio,
        bool isEnabled,
        double volume)
    {
        Definition = definition;
        _audio = audio;
        IconUri = new Uri($"ms-appx:///Assets/Icons/{definition.IconFileName}");
        Volume = Math.Clamp(volume, 0, 1);
        IsEnabled = isEnabled;
        // The property setters above skip the callback when the value equals the default,
        // so a saved volume of 0 would never reach the audio engine.
        _audio.SetSoundVolume(Id, Volume);
    }

    public SoundDefinition Definition { get; }

    public string Id => Definition.Id;

    public string Title => Definition.Title;

    public Uri IconUri { get; }

    public string ToggleAutomationName => $"Turn {Title} on or off";

    public string VolumeAutomationName => $"{Title} volume";

    public event EventHandler? EnabledChanged;

    public event EventHandler<Exception>? Failed;

    public Exception? LastAudioError { get; private set; }

    [ObservableProperty]
    public partial bool IsEnabled { get; set; }

    [ObservableProperty]
    public partial double Volume { get; set; }

    partial void OnIsEnabledChanged(bool value)
    {
        try
        {
            _audio.SetSoundEnabled(Id, value);
        }
        catch (Exception exception)
        {
            LastAudioError = exception;
            if (value)
            {
                IsEnabled = false;
            }

            Failed?.Invoke(this, exception);
            return;
        }

        EnabledChanged?.Invoke(this, EventArgs.Empty);
    }

    partial void OnVolumeChanged(double value) => _audio.SetSoundVolume(Id, value);
}
