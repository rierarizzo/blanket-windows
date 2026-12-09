using System.Runtime.InteropServices;
using Microsoft.Extensions.DependencyInjection;
using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Windows.Graphics;

namespace Blanket;

public sealed partial class MainWindow : Window
{
    private const double MinimumWindowWidth = 720;
    private const double MinimumWindowHeight = 540;
    private const double DefaultWindowWidth = 960;
    private const double DefaultWindowHeight = 700;

    private readonly MainPage _mainPage;
    private readonly IServiceProvider _services;
    private XamlRoot? _xamlRoot;

    public MainWindow(MainPage mainPage, IServiceProvider services)
    {
        _mainPage = mainPage;
        _services = services;
        InitializeComponent();

        ExtendsContentIntoTitleBar = true;
        SetTitleBar(AppTitleBar);
        AppWindow.SetIcon(Path.Combine(AppContext.BaseDirectory, "Assets", "AppIcon.ico"));

        _mainPage.SettingsRequested += OnSettingsRequested;
        ShowSounds();
        RootFrame.Loaded += OnRootFrameLoaded;
        ResizeToDefault();
        FirstFrameReveal.Attach(this);
    }

    private void OnSettingsRequested(object? sender, EventArgs args)
    {
        RootFrame.Content = _services.GetRequiredService<SettingsPage>();
        AppTitleBar.IsBackButtonVisible = true;
        AppTitleBar.Subtitle = "Settings";
    }

    private void OnBackRequested(TitleBar sender, object args) => ShowSounds();

    private void ShowSounds()
    {
        RootFrame.Content = _mainPage;
        AppTitleBar.IsBackButtonVisible = false;
        AppTitleBar.Subtitle = "Listen to different sounds";
    }

    private void OnRootFrameLoaded(object sender, RoutedEventArgs e)
    {
        RootFrame.Loaded -= OnRootFrameLoaded;
        _xamlRoot = RootFrame.XamlRoot;

        if (_xamlRoot is not null)
        {
            _xamlRoot.Changed += OnXamlRootChanged;
        }

        UpdateMinimumSize();
    }

    // AppWindow sizes are physical pixels, so the logical size must be scaled by the DPI. Doing it before
    // the window is shown keeps the resize out of the startup animation.
    private void ResizeToDefault()
    {
        var scale = GetDpiForWindow(WinRT.Interop.WindowNative.GetWindowHandle(this)) / 96.0;
        var workArea = GetWorkArea();
        AppWindow.Resize(new SizeInt32(
            Math.Min((int)Math.Round(DefaultWindowWidth * scale), workArea.Width),
            Math.Min((int)Math.Round(DefaultWindowHeight * scale), workArea.Height)));
    }

    private RectInt32 GetWorkArea() =>
        DisplayArea.GetFromWindowId(AppWindow.Id, DisplayAreaFallback.Primary).WorkArea;

    [DllImport("user32.dll")]
    private static extern int GetDpiForWindow(nint hwnd);

    private void OnXamlRootChanged(XamlRoot sender, XamlRootChangedEventArgs args) =>
        UpdateMinimumSize();

    private void UpdateMinimumSize()
    {
        if (AppWindow.Presenter is not OverlappedPresenter presenter)
        {
            return;
        }

        var scale = RootFrame.XamlRoot?.RasterizationScale ?? 1;
        var workArea = GetWorkArea();
        presenter.PreferredMinimumWidth = Math.Min(
            (int)Math.Round(MinimumWindowWidth * scale),
            workArea.Width);
        presenter.PreferredMinimumHeight = Math.Min(
            (int)Math.Round(MinimumWindowHeight * scale),
            workArea.Height);
    }
}
