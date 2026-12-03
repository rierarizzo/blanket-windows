using Microsoft.UI.Xaml;
using Windows.Graphics;

namespace Blanket;

public sealed partial class MainWindow : Window
{
    public MainWindow(MainPage mainPage)
    {
        InitializeComponent();

        ExtendsContentIntoTitleBar = true;
        SetTitleBar(AppTitleBar);
        AppWindow.SetIcon("Assets/AppIcon.ico");
        AppWindow.Resize(new SizeInt32(960, 700));

        RootFrame.Content = mainPage;
    }
}
