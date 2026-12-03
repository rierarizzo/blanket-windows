using Blanket.ViewModels;
using Microsoft.UI.Xaml.Controls;

namespace Blanket;

public sealed partial class MainPage : Page
{
    public MainPage(MainViewModel viewModel)
    {
        ViewModel = viewModel;
        InitializeComponent();
        DataContext = viewModel;
    }

    public MainViewModel ViewModel { get; }
}
