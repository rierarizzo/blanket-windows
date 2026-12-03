using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Windows.Graphics;

namespace Blanket;

public sealed partial class MainWindow : Window
{
    private const double MinimumWindowWidth = 720;
    private const double MinimumWindowHeight = 540;

    private XamlRoot? _xamlRoot;

    public MainWindow(MainPage mainPage)
    {
        InitializeComponent();

        ExtendsContentIntoTitleBar = true;
        SetTitleBar(AppTitleBar);
        AppWindow.SetIcon("Assets/AppIcon.ico");
        AppWindow.Resize(new SizeInt32(960, 700));

        RootFrame.Content = mainPage;
        RootFrame.Loaded += OnRootFrameLoaded;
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
