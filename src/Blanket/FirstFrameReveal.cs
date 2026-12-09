using System.Diagnostics;
using System.Runtime.InteropServices;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Media;
using WinRT.Interop;

namespace Blanket;

/// <summary>
/// Holds the window back until XAML has drawn its first frames, then shows it. WinUI shows the window
/// before XAML paints into it, so without this the empty window (and its resize) is what the system
/// open animation plays over.
/// </summary>
internal sealed class FirstFrameReveal
{
    private const uint WmWindowPosChanging = 0x0046;
    private const uint SwpShowWindow = 0x0040;
    private const int SwShow = 5;
    private const int MinimumFramesBeforeShow = 2;
    private static readonly TimeSpan MinimumRevealWait = TimeSpan.FromMilliseconds(32);

    [StructLayout(LayoutKind.Sequential)]
    private struct WindowPos
    {
        public nint Hwnd;
        public nint HwndInsertAfter;
        public int X;
        public int Y;
        public int Cx;
        public int Cy;
        public uint Flags;
    }

    [UnmanagedFunctionPointer(CallingConvention.Winapi)]
    private delegate nint SubclassProc(nint hwnd, uint message, nint wParam, nint lParam, nint id, nint data);

    [DllImport("comctl32.dll", SetLastError = true)]
    private static extern bool SetWindowSubclass(nint hwnd, SubclassProc proc, nint id, nint data);

    [DllImport("comctl32.dll")]
    private static extern bool RemoveWindowSubclass(nint hwnd, SubclassProc proc, nint id);

    [DllImport("comctl32.dll")]
    private static extern nint DefSubclassProc(nint hwnd, uint message, nint wParam, nint lParam);

    [DllImport("user32.dll")]
    private static extern bool ShowWindow(nint hwnd, int command);

    [DllImport("user32.dll")]
    private static extern bool SetForegroundWindow(nint hwnd);

    private readonly nint _hwnd;
    private readonly SubclassProc _proc;
    private readonly DispatcherTimer _fallback;
    private bool _shown;
    private bool _contentLoaded;
    private int _frames;
    private Stopwatch? _renderingClock;

    private FirstFrameReveal(Window window)
    {
        _hwnd = WindowNative.GetWindowHandle(window);
        // Held in a field: the subclass calls into this delegate long after Attach returns.
        _proc = OnWindowMessage;
        SetWindowSubclass(_hwnd, _proc, 1, 0);

        // Frames rendered before the content loads are empty ones, so they do not count.
        if (window.Content is FrameworkElement content)
        {
            content.Loaded += OnContentLoaded;
        }

        CompositionTarget.Rendering += OnRendering;

        // A window nobody can see may never be told to draw, so cap how long the wait can last.
        _fallback = new DispatcherTimer { Interval = TimeSpan.FromSeconds(1) };
        _fallback.Tick += (_, _) => Reveal();
        _fallback.Start();
    }

    /// <summary>Call after the window and its content exist, before <see cref="Window.Activate"/>.</summary>
    public static void Attach(Window window) => _ = new FirstFrameReveal(window);

    private void OnContentLoaded(object sender, RoutedEventArgs e)
    {
        ((FrameworkElement)sender).Loaded -= OnContentLoaded;
        _contentLoaded = true;
    }

    private void OnRendering(object? sender, object e)
    {
        // Rendering fires before the frame it announces is composed, and the first frames of a cold start
        // still go out half empty. Both limits are needed: frame counts alone are refresh-rate dependent
        // (two frames are 33 ms at 60 Hz and 8 ms at 240 Hz), so the wait is also measured in time.
        _renderingClock ??= Stopwatch.StartNew();
        if (!_contentLoaded || ++_frames < MinimumFramesBeforeShow || _renderingClock.Elapsed < MinimumRevealWait)
        {
            return;
        }

        Reveal();
    }

    private void Reveal()
    {
        if (_shown)
        {
            return;
        }

        _shown = true;
        CompositionTarget.Rendering -= OnRendering;
        _fallback.Stop();
        RemoveWindowSubclass(_hwnd, _proc, 1);

        ShowWindow(_hwnd, SwShow);
        // Activate() asked for the foreground while the window was still hidden, so ask again.
        SetForegroundWindow(_hwnd);
    }

    private nint OnWindowMessage(nint hwnd, uint message, nint wParam, nint lParam, nint id, nint data)
    {
        if (!_shown && message == WmWindowPosChanging)
        {
            // Refusing the show here is the only way to keep the system's open animation for later.
            var pos = Marshal.PtrToStructure<WindowPos>(lParam);
            pos.Flags &= ~SwpShowWindow;
            Marshal.StructureToPtr(pos, lParam, false);
        }

        return DefSubclassProc(hwnd, message, wParam, lParam);
    }
}
