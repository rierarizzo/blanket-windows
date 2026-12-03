using Blanket.Core;
using Blanket.Core.Services;
using Blanket.ViewModels;
using Microsoft.Extensions.DependencyInjection;
using Microsoft.Extensions.Hosting;
using Microsoft.UI.Xaml;
using Windows.Storage;

namespace Blanket;

public partial class App : Application
{
    public IHost Host { get; }

    private Window? _window;

    public App()
    {
        InitializeComponent();

        Host = Microsoft.Extensions.Hosting.Host.CreateDefaultBuilder()
            .UseContentRoot(AppContext.BaseDirectory)
            .ConfigureServices(services =>
            {
                services.AddSingleton<IStateStore>(_ => new JsonStateStore(
                    Path.Combine(ApplicationData.Current.LocalFolder.Path, "state.json")));
                services.AddSingleton<IAudioService>(_ => new AudioService(
                    BuiltInSounds.All,
                    Path.Combine(AppContext.BaseDirectory, "Assets", "Sounds")));
                services.AddSingleton<MainViewModel>();
                services.AddTransient<MainPage>();
                services.AddTransient<MainWindow>();
            })
            .Build();
    }

    protected override void OnLaunched(LaunchActivatedEventArgs args)
    {
        _window = Host.Services.GetRequiredService<MainWindow>();
        _window.Closed += (_, _) => Host.Dispose();
        _window.Activate();
    }
}
