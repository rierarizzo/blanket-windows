using System.Runtime.InteropServices;

namespace Blanket;

/// <summary>
/// Notification-area icon with a Play, Pause and Close menu. It lives on its own hidden
/// window so the WinUI window keeps its own message handling.
/// </summary>
public sealed partial class TrayIcon : IDisposable
{
    private const string WindowClassName = "Blanket.TrayIcon";
    private const uint CallbackMessage = 0x8000 + 1; // WM_APP + 1
    private const uint IconId = 1;
    private const uint NimAdd = 0;
    private const uint NimDelete = 2;
    private const uint NimSetVersion = 4;
    private const uint NotifyIconVersion = 4;
    private const uint NifMessage = 0x01;
    private const uint NifIcon = 0x02;
    private const uint NifTip = 0x04;
    private const uint WsPopup = 0x80000000;
    private const uint WmNull = 0x0000;
    private const uint WmUser = 0x0400;
    private const uint NinSelect = WmUser; // single click, NOTIFYICON_VERSION_4
    private const uint NinKeySelect = WmUser + 1;
    private const uint WmContextMenu = 0x007B;
    private const uint WmLButtonUp = 0x0202;
    private const uint WmLButtonDblClk = 0x0203;
    private const uint WmRButtonUp = 0x0205;
    private const uint MfString = 0x0000;
    private const uint MfGrayed = 0x0001;
    private const uint MfSeparator = 0x0800;
    private const uint TpmRightButton = 0x0002;
    private const uint TpmReturnCmd = 0x0100;
    private const uint ImageIcon = 1;
    private const uint LrLoadFromFile = 0x0010;
    private const uint LrDefaultSize = 0x0040;
    private const int PlayCommand = 1;
    private const int PauseCommand = 2;
    private const int CloseCommand = 3;
    private const int IdiApplication = 32512;

    private static readonly WindowProcCallback WindowProcedure = OnWindowMessage;
    private static TrayIcon? s_current;

    private readonly nint _window;
    private readonly nint _icon;
    private readonly bool _ownsIcon;
    private NOTIFYICONDATAW _data;
    private bool _isPlaying;
    private bool _hasActiveSounds;
    private bool _disposed;

    static TrayIcon()
    {
        var windowClass = new WNDCLASSW
        {
            lpfnWndProc = Marshal.GetFunctionPointerForDelegate(WindowProcedure),
            hInstance = GetModuleHandleW(null),
            lpszClassName = WindowClassName
        };
        RegisterClassW(ref windowClass);
    }

    public TrayIcon(string iconPath, string tooltip)
    {
        _icon = LoadImageW(0, iconPath, ImageIcon, 0, 0, LrLoadFromFile | LrDefaultSize);
        _ownsIcon = _icon != 0;
        if (_icon == 0)
        {
            _icon = LoadIconW(0, IdiApplication);
        }

        _window = CreateWindowExW(
            0, WindowClassName, string.Empty, WsPopup, 0, 0, 0, 0, 0, 0, GetModuleHandleW(null), 0);
        if (_window == 0)
        {
            return;
        }

        s_current = this;

        _data = new NOTIFYICONDATAW
        {
            cbSize = Marshal.SizeOf<NOTIFYICONDATAW>(),
            hWnd = _window,
            uID = IconId,
            uFlags = NifMessage | NifIcon | NifTip,
            uCallbackMessage = CallbackMessage,
            hIcon = _icon,
            szTip = tooltip,
            szInfo = string.Empty,
            szInfoTitle = string.Empty
        };

        if (!Shell_NotifyIconW(NimAdd, ref _data))
        {
            return;
        }

        // Version 4 puts the notification in lParam and the anchor point in wParam.
        _data.uTimeoutOrVersion = NotifyIconVersion;
        Shell_NotifyIconW(NimSetVersion, ref _data);
    }

    public event EventHandler? ShowRequested;

    public event EventHandler? PlayRequested;

    public event EventHandler? PauseRequested;

    public event EventHandler? CloseRequested;

    public void Update(bool isPlaying, bool hasActiveSounds)
    {
        _isPlaying = isPlaying;
        _hasActiveSounds = hasActiveSounds;
    }

    public void Dispose()
    {
        if (_disposed)
        {
            return;
        }

        _disposed = true;
        if (s_current == this)
        {
            s_current = null;
        }

        if (_window != 0)
        {
            Shell_NotifyIconW(NimDelete, ref _data);
            DestroyWindow(_window);
        }

        if (_ownsIcon)
        {
            DestroyIcon(_icon);
        }
    }

    private static nint OnWindowMessage(nint window, uint message, nint wParam, nint lParam)
    {
        if (s_current is { } tray)
        {
            return tray.HandleMessage(message, wParam, lParam);
        }

        return DefWindowProcW(window, message, wParam, lParam);
    }

    private nint HandleMessage(uint message, nint wParam, nint lParam)
    {
        if (message != CallbackMessage)
        {
            return DefWindowProcW(_window, message, wParam, lParam);
        }

        switch ((uint)lParam & 0xFFFF)
        {
            case NinSelect:
            case NinKeySelect:
            case WmLButtonUp:
            case WmLButtonDblClk:
                ShowRequested?.Invoke(this, EventArgs.Empty);
                break;
            case WmContextMenu:
            case WmRButtonUp:
                var x = (short)((long)wParam & 0xFFFF);
                var y = (short)(((long)wParam >> 16) & 0xFFFF);
                ShowMenu(x, y);
                break;
        }

        return 0;
    }

    private void ShowMenu(int x, int y)
    {
        var canPlay = _hasActiveSounds && !_isPlaying;
        var canPause = _hasActiveSounds && _isPlaying;

        var menu = CreatePopupMenu();
        AppendMenuW(menu, MfString | (canPlay ? 0 : MfGrayed), PlayCommand, "Play");
        AppendMenuW(menu, MfString | (canPause ? 0 : MfGrayed), PauseCommand, "Pause");
        AppendMenuW(menu, MfSeparator, 0, null);
        AppendMenuW(menu, MfString, CloseCommand, "Close");

        if (x == 0 && y == 0)
        {
            GetCursorPos(out var cursor);
            x = cursor.X;
            y = cursor.Y;
        }

        // Without a foreground window the menu stays open when the user clicks elsewhere.
        SetForegroundWindow(_window);
        var command = TrackPopupMenuEx(menu, TpmRightButton | TpmReturnCmd, x, y, _window, 0);
        PostMessageW(_window, WmNull, 0, 0);
        DestroyMenu(menu);

        var requested = command switch
        {
            PlayCommand => PlayRequested,
            PauseCommand => PauseRequested,
            CloseCommand => CloseRequested,
            _ => null
        };
        requested?.Invoke(this, EventArgs.Empty);
    }

    private delegate nint WindowProcCallback(nint window, uint message, nint wParam, nint lParam);

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    private struct WNDCLASSW
    {
        public uint style;
        public nint lpfnWndProc;
        public int cbClsExtra;
        public int cbWndExtra;
        public nint hInstance;
        public nint hIcon;
        public nint hCursor;
        public nint hbrBackground;
        public string? lpszMenuName;
        public string lpszClassName;
    }

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    private struct NOTIFYICONDATAW
    {
        public int cbSize;
        public nint hWnd;
        public uint uID;
        public uint uFlags;
        public uint uCallbackMessage;
        public nint hIcon;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 128)]
        public string szTip;
        public uint dwState;
        public uint dwStateMask;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 256)]
        public string szInfo;
        public uint uTimeoutOrVersion;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 64)]
        public string szInfoTitle;
        public uint dwInfoFlags;
        public Guid guidItem;
        public nint hBalloonIcon;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct POINT
    {
        public int X;
        public int Y;
    }

    [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern ushort RegisterClassW(ref WNDCLASSW windowClass);

    [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern nint CreateWindowExW(
        uint exStyle,
        string className,
        string windowName,
        uint style,
        int x,
        int y,
        int width,
        int height,
        nint parent,
        nint menu,
        nint instance,
        nint parameters);

    [DllImport("user32.dll")]
    private static extern nint DefWindowProcW(nint window, uint message, nint wParam, nint lParam);

    [DllImport("user32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool DestroyWindow(nint window);

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern nint GetModuleHandleW(string? moduleName);

    [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern nint LoadImageW(
        nint instance, string name, uint type, int width, int height, uint load);

    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern nint LoadIconW(nint instance, nint name);

    [DllImport("user32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool DestroyIcon(nint icon);

    [DllImport("shell32.dll", CharSet = CharSet.Unicode)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool Shell_NotifyIconW(uint message, ref NOTIFYICONDATAW data);

    [DllImport("user32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool GetCursorPos(out POINT point);

    [DllImport("user32.dll")]
    private static extern nint CreatePopupMenu();

    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool AppendMenuW(nint menu, uint flags, nuint item, string? text);

    [DllImport("user32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool DestroyMenu(nint menu);

    [DllImport("user32.dll")]
    private static extern int TrackPopupMenuEx(
        nint menu, uint flags, int x, int y, nint window, nint parameters);

    [DllImport("user32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool SetForegroundWindow(nint window);

    [DllImport("user32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool PostMessageW(nint window, uint message, nint wParam, nint lParam);
}
