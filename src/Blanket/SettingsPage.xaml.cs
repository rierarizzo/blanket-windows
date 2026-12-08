using Blanket.ViewModels;
using Microsoft.UI.Xaml.Controls;

namespace Blanket;

public sealed partial class SettingsPage : Page
{
    public SettingsPage(SettingsViewModel viewModel)
    {
        ViewModel = viewModel;
        InitializeComponent();
    }

    public SettingsViewModel ViewModel { get; }
}
