using System.ComponentModel;
using Blanket.Core;
using Blanket.Core.Services;
using Blanket.ViewModels;
using Microsoft.Extensions.DependencyInjection;
using Microsoft.UI;
using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Microsoft.Windows.AppLifecycle;
using Windows.Storage;

namespace Blanket;

public partial class App : Application
{
    public IServiceProvider Services { get; }

    private Window? _window;
    private TrayIcon? _tray;
    private bool _isExiting;

    private SettingsViewModel Settings => Services.GetRequiredService<SettingsViewModel>();

    private MainViewModel ViewModel => Services.GetRequiredService<MainViewModel>();

    public App()
    {
        InitializeComponent();

        AppInstance.GetCurrent().Activated += (_, _) =>
            _window?.DispatcherQueue.TryEnqueue(ShowWindow);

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
        _window.AppWindow.Closing += OnWindowClosing;
        _window.Closed += OnWindowClosed;
        StartTrayIcon();
        ApplyTheme();
        _window.Activate();
    }

    private void StartTrayIcon()
    {
        _tray = new TrayIcon(
            Path.Combine(AppContext.BaseDirectory, "Assets", "AppIcon.ico"), "Blanket");
        _tray.ShowRequested += (_, _) => ShowWindow();
        _tray.PlayRequested += (_, _) => SetPlayback(play: true);
        _tray.PauseRequested += (_, _) => SetPlayback(play: false);
        _tray.CloseRequested += (_, _) => ExitApp();
        ViewModel.PropertyChanged += OnPlaybackStateChanged;
        UpdateTray();
    }

    private void OnWindowClosed(object sender, WindowEventArgs args)
    {
        Settings.ThemeChanged -= OnThemeChanged;
        ViewModel.PropertyChanged -= OnPlaybackStateChanged;
        _tray?.Dispose();
        _tray = null;
        (Services as IDisposable)?.Dispose();
    }

    // Closing while audio plays keeps the sounds running in the tray; otherwise the app quits.
    private void OnWindowClosing(AppWindow sender, AppWindowClosingEventArgs args)
    {
        if (_isExiting || !ViewModel.IsPlaying)
        {
            return;
        }

        args.Cancel = true;
        sender.Hide();
    }

    private void ShowWindow()
    {
        _window?.AppWindow.Show();
        _window?.Activate();
    }

    private void ExitApp()
    {
        _isExiting = true;
        _window?.Close();
    }

    private void SetPlayback(bool play)
    {
        var viewModel = ViewModel;
        if (viewModel.IsPlaying == play || !viewModel.TogglePlaybackCommand.CanExecute(null))
        {
            return;
        }

        viewModel.TogglePlaybackCommand.Execute(null);
    }

    private void OnPlaybackStateChanged(object? sender, PropertyChangedEventArgs args)
    {
        if (args.PropertyName is nameof(MainViewModel.IsPlaying) or nameof(MainViewModel.HasActiveSounds))
        {
            UpdateTray();
        }
    }

    private void UpdateTray() => _tray?.Update(ViewModel.IsPlaying, ViewModel.HasActiveSounds);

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
