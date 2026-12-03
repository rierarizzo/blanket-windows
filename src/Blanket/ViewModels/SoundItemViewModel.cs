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
    }

    public SoundDefinition Definition { get; }

    public string Id => Definition.Id;

    public string Title => Definition.Title;

    public Uri IconUri { get; }

    public string ToggleAutomationName => $"Turn {Title} on or off";

    public string VolumeAutomationName => $"{Title} volume";

    public event EventHandler? EnabledChanged;

    [ObservableProperty]
    public partial bool IsEnabled { get; set; }

    [ObservableProperty]
    [NotifyPropertyChangedFor(nameof(VolumeText))]
    public partial double Volume { get; set; }

    public string VolumeText => $"{Math.Round(Volume * 100)}%";

    partial void OnIsEnabledChanged(bool value)
    {
        _audio.SetSoundEnabled(Id, value);
        EnabledChanged?.Invoke(this, EventArgs.Empty);
    }

    partial void OnVolumeChanged(double value) => _audio.SetSoundVolume(Id, value);
}
