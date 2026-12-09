using System.Collections.ObjectModel;
using System.Diagnostics;
using Blanket.Core;
using Blanket.Core.Models;
using Blanket.Core.Services;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Blanket.ViewModels;

public sealed partial class MainViewModel : ObservableObject, IDisposable
{
    private readonly IAudioService _audio;
    private readonly IStateStore _store;

    public MainViewModel(IAudioService audio, IStateStore store)
    {
        _audio = audio;
        _store = store;
        _audio.PlaybackStopped += OnPlaybackStopped;

        var state = store.Load();
        MasterVolume = Math.Clamp(state.MasterVolume, 0, 1);

        foreach (var definition in BuiltInSounds.All)
        {
            state.Sounds.TryGetValue(definition.Id, out var saved);
            var item = new SoundItemViewModel(
                definition,
                audio,
                saved?.IsEnabled ?? false,
                saved?.Volume ?? 0.5);

            item.EnabledChanged += OnSoundEnabledChanged;
            item.Failed += OnSoundFailed;
            Sounds.Add(item);

            if (item.LastAudioError is not null)
            {
                OnSoundFailed(item, item.LastAudioError);
            }
        }

        HasActiveSounds = Sounds.Any(sound => sound.IsEnabled);
        _audio.SetMasterVolume(MasterVolume);
    }

    public ObservableCollection<SoundItemViewModel> Sounds { get; } = [];

    [ObservableProperty]
    public partial double MasterVolume { get; set; }

    [ObservableProperty]
    [NotifyPropertyChangedFor(nameof(PlayPauseGlyph))]
    [NotifyPropertyChangedFor(nameof(PlayPauseText))]
    public partial bool IsPlaying { get; set; }

    [ObservableProperty]
    [NotifyCanExecuteChangedFor(nameof(TogglePlaybackCommand))]
    public partial bool HasActiveSounds { get; set; }

    [ObservableProperty]
    [NotifyPropertyChangedFor(nameof(HasError))]
    public partial string? ErrorMessage { get; set; }

    public string PlayPauseGlyph => IsPlaying ? "\uE769" : "\uE768";

    public string PlayPauseText => IsPlaying ? "Pause" : "Play";

    public bool HasError => !string.IsNullOrEmpty(ErrorMessage);

    [RelayCommand(CanExecute = nameof(HasActiveSounds))]
    private void TogglePlayback()
    {
        try
        {
            if (IsPlaying)
            {
                _audio.Pause();
                IsPlaying = false;
            }
            else
            {
                _audio.Play();
                IsPlaying = true;
            }

            ErrorMessage = null;
        }
        catch (Exception exception)
        {
            Debug.WriteLine(exception);
            IsPlaying = false;
            ErrorMessage = "Playback could not start. Check your audio output and try again.";
        }
    }

    partial void OnMasterVolumeChanged(double value) => _audio.SetMasterVolume(value);

    public void Dispose()
    {
        _audio.PlaybackStopped -= OnPlaybackStopped;
        SaveState();
    }

    private void SaveState()
    {
        try
        {
            var state = _store.Load();
            state.MasterVolume = MasterVolume;
            state.Sounds = Sounds.ToDictionary(
                sound => sound.Id,
                sound => new SoundState
                {
                    IsEnabled = sound.IsEnabled,
                    Volume = sound.Volume
                });
            _store.Save(state);
        }
        catch (Exception exception)
        {
            Debug.WriteLine(exception);
        }
    }

    private void OnSoundFailed(object? sender, Exception exception)
    {
        Debug.WriteLine(exception);
        var title = (sender as SoundItemViewModel)?.Title ?? "A sound";
        ErrorMessage = $"'{title}' could not be loaded. Reinstall the app to repair its audio files.";
    }

    private void OnSoundEnabledChanged(object? sender, EventArgs args)
    {
        var hadActiveSounds = HasActiveSounds;
        HasActiveSounds = Sounds.Any(sound => sound.IsEnabled);

        if (!HasActiveSounds && IsPlaying)
        {
            _audio.Pause();
            IsPlaying = false;
        }
        else if (!hadActiveSounds && HasActiveSounds && !IsPlaying)
        {
            TogglePlayback();
        }

        SaveState();
    }

    private void OnPlaybackStopped(object? sender, Exception? exception)
    {
        IsPlaying = false;
        if (exception is null)
        {
            return;
        }

        Debug.WriteLine(exception);
        ErrorMessage = "Playback stopped. Check your audio output and try again.";
    }
}
