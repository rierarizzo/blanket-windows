using System.Diagnostics;
using Blanket.Core.Services;
using CommunityToolkit.Mvvm.ComponentModel;
using Windows.ApplicationModel;

namespace Blanket.ViewModels;

public sealed class SettingsViewModel : ObservableObject
{
    private readonly IStateStore _store;
    private int _selectedThemeIndex;

    public SettingsViewModel(MainViewModel main, IStateStore store)
    {
        Main = main;
        _store = store;
        _selectedThemeIndex = store.Load().Theme switch
        {
            "Light" => 1,
            "Dark" => 2,
            _ => 0
        };

        var version = Package.Current.Id.Version;
        Version = $"{version.Major}.{version.Minor}.{version.Build}.{version.Revision}";
    }

    public MainViewModel Main { get; }

    public string Version { get; }

    public int SelectedThemeIndex
    {
        get => _selectedThemeIndex;
        set
        {
            value = Math.Clamp(value, 0, 2);
            if (!SetProperty(ref _selectedThemeIndex, value))
            {
                return;
            }

            try
            {
                var state = _store.Load();
                state.Theme = value switch
                {
                    1 => "Light",
                    2 => "Dark",
                    _ => "System"
                };
                _store.Save(state);
            }
            catch (Exception exception)
            {
                Debug.WriteLine(exception);
            }

            ThemeChanged?.Invoke(this, EventArgs.Empty);
        }
    }

    public event EventHandler? ThemeChanged;
}
