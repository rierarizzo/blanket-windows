using Blanket.Core;
using Blanket.Core.Services;
using Blanket.ViewModels;
using Microsoft.Extensions.DependencyInjection;
using Microsoft.UI;
using Microsoft.UI.Xaml;
using Microsoft.Windows.AppLifecycle;
using Windows.Storage;

namespace Blanket;

public partial class App : Application
{
    public IServiceProvider Services { get; }

    private Window? _window;

    private SettingsViewModel Settings => Services.GetRequiredService<SettingsViewModel>();

    public App()
    {
        InitializeComponent();

        AppInstance.GetCurrent().Activated += (_, _) =>
            _window?.DispatcherQueue.TryEnqueue(() => _window.Activate());

        Services = new ServiceCollection()
            .AddSingleton<IStateStore>(_ => new JsonStateStore(
                Path.Combine(ApplicationData.Current.LocalFolder.Path, "state.json")))
            .AddSingleton<IAudioService>(_ => new AudioService(
                BuiltInSounds.All,
                Path.Combine(AppContext.BaseDirectory, "Assets", "Sounds")))
            .AddSingleton<MainViewModel>()
            .AddSingleton<SettingsViewModel>()
            .AddTransient<MainPage>()
            .AddTransient<MainWindow>()
            .AddTransient<SettingsPage>()
            .BuildServiceProvider();
    }

    protected override void OnLaunched(LaunchActivatedEventArgs args)
    {
        Settings.ThemeChanged += OnThemeChanged;
        _window = Services.GetRequiredService<MainWindow>();
        _window.Closed += (_, _) =>
        {
            Settings.ThemeChanged -= OnThemeChanged;
            (Services as IDisposable)?.Dispose();
        };
        ApplyTheme();
        _window.Activate();
    }

    private void OnThemeChanged(object? sender, EventArgs args) => ApplyTheme();

    private void ApplyTheme()
    {
        var theme = Settings.SelectedThemeIndex switch
        {
            1 => ElementTheme.Light,
            2 => ElementTheme.Dark,
            _ => ElementTheme.Default
        };

        SetTheme(_window, theme);
    }

    private static void SetTheme(Window? window, ElementTheme theme)
    {
        if (window?.Content is not FrameworkElement content)
        {
            return;
        }

        content.RequestedTheme = theme;

        // High Contrast supplies its own caption button colors; overriding them hides it.
        if (new Windows.UI.ViewManagement.AccessibilitySettings().HighContrast)
        {
            return;
        }

        Windows.UI.Color? foreground = theme switch
        {
            ElementTheme.Light => Colors.Black,
            ElementTheme.Dark => Colors.White,
            _ => null
        };
        var titleBar = window.AppWindow.TitleBar;
        titleBar.ButtonForegroundColor = foreground;
        titleBar.ButtonInactiveForegroundColor = foreground;
        titleBar.ButtonHoverForegroundColor = foreground;
        titleBar.ButtonPressedForegroundColor = foreground;
    }
}
