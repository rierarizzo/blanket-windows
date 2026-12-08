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
    private readonly SettingsPage _settingsPage;
    private XamlRoot? _xamlRoot;

    public MainWindow(MainPage mainPage, SettingsPage settingsPage)
    {
        _mainPage = mainPage;
        _settingsPage = settingsPage;
        InitializeComponent();

        ExtendsContentIntoTitleBar = true;
        SetTitleBar(AppTitleBar);
        AppWindow.SetIcon(Path.Combine(AppContext.BaseDirectory, "Assets", "AppIcon.ico"));

        RootFrame.Content = _mainPage;
        RootNavigationView.SelectedItem = RootNavigationView.MenuItems[0];
        RootFrame.Loaded += OnRootFrameLoaded;
    }

    private void OnPaneToggleRequested(TitleBar sender, object args) =>
        RootNavigationView.IsPaneOpen = !RootNavigationView.IsPaneOpen;

    private void OnNavigationSelectionChanged(
        NavigationView sender,
        NavigationViewSelectionChangedEventArgs args) =>
        RootFrame.Content = args.IsSettingsSelected ? _settingsPage : _mainPage;

    private void OnRootFrameLoaded(object sender, RoutedEventArgs e)
    {
        RootFrame.Loaded -= OnRootFrameLoaded;
        _xamlRoot = RootFrame.XamlRoot;

        if (_xamlRoot is not null)
        {
            _xamlRoot.Changed += OnXamlRootChanged;
        }

        // AppWindow sizes are physical pixels, so the logical size must be scaled by the DPI.
        var scale = _xamlRoot?.RasterizationScale ?? 1;
        AppWindow.Resize(new SizeInt32(
            (int)Math.Round(DefaultWindowWidth * scale),
            (int)Math.Round(DefaultWindowHeight * scale)));

        UpdateMinimumSize();
    }

    private void OnXamlRootChanged(XamlRoot sender, XamlRootChangedEventArgs args) =>
        UpdateMinimumSize();

    private void UpdateMinimumSize()
    {
        if (AppWindow.Presenter is not OverlappedPresenter presenter)
        {
            return;
        }

        var scale = RootFrame.XamlRoot?.RasterizationScale ?? 1;
        presenter.PreferredMinimumWidth = (int)Math.Round(MinimumWindowWidth * scale);
        presenter.PreferredMinimumHeight = (int)Math.Round(MinimumWindowHeight * scale);
    }
}
