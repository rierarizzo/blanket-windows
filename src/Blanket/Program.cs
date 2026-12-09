using Microsoft.UI.Dispatching;
using Microsoft.UI.Xaml;
using Microsoft.Windows.AppLifecycle;

namespace Blanket;

public static class Program
{
    private const string InstanceKey = "main";

    [STAThread]
    private static int Main(string[] args)
    {
        WinRT.ComWrappersSupport.InitializeComWrappers();

        if (!RedirectToExistingInstance())
        {
            Application.Start(parameters =>
            {
                var context = new DispatcherQueueSynchronizationContext(DispatcherQueue.GetForCurrentThread());
                SynchronizationContext.SetSynchronizationContext(context);
                _ = new App();
            });
        }

        return 0;
    }

    private static bool RedirectToExistingInstance()
    {
        var instance = AppInstance.FindOrRegisterForKey(InstanceKey);
        if (instance.IsCurrent)
        {
            return false;
        }

        var activation = AppInstance.GetCurrent().GetActivatedEventArgs();
        var completed = new ManualResetEventSlim();
        _ = Task.Run(async () =>
        {
            await instance.RedirectActivationToAsync(activation);
            completed.Set();
        });
        completed.Wait();
        return true;
    }
}
