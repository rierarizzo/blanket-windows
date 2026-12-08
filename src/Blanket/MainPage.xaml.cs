using Blanket.ViewModels;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;

namespace Blanket;

public sealed partial class MainPage : Page
{
    public MainPage(MainViewModel viewModel)
    {
        ViewModel = viewModel;
        InitializeComponent();
    }

    public MainViewModel ViewModel { get; }

    public event EventHandler? SettingsRequested;

    public static Visibility VisibleWhenFalse(bool value) =>
        value ? Visibility.Collapsed : Visibility.Visible;

    public static Visibility VisibleWhenTrue(bool value) =>
        value ? Visibility.Visible : Visibility.Collapsed;

    public static double IconEmphasis(bool isEnabled) => isEnabled ? 1 : 0.7;

    private void OnSettingsClick(object sender, RoutedEventArgs args) =>
        SettingsRequested?.Invoke(this, EventArgs.Empty);

    // Breakpoint handled in code: the header reflows below 900 epx.
    private void OnLayoutSizeChanged(object sender, SizeChangedEventArgs args)
    {
        var wide = args.NewSize.Width >= 900;
        ContentGrid.Padding = wide ? new Thickness(32, 28, 32, 48) : new Thickness(16, 20, 16, 40);
        Grid.SetRow(HeaderCommands, wide ? 0 : 1);
        Grid.SetColumn(HeaderCommands, wide ? 1 : 0);
        HeaderCommands.HorizontalAlignment = wide ? HorizontalAlignment.Right : HorizontalAlignment.Left;
    }
}
