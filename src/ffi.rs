// SPDX-License-Identifier: MIT
//! Declaraciones mínimas de la API de Windows que usa el widget.
//!
//! Están escritas a mano (sin `windows-sys` ni `windows`) para que el
//! proyecto no tenga ninguna dependencia externa y el binario sea diminuto.

#![allow(non_snake_case, non_camel_case_types, dead_code)]

use core::ffi::c_void;

pub type BOOL = i32;
pub type UINT = u32;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type HWND = *mut c_void;
pub type HDC = *mut c_void;
pub type HINSTANCE = *mut c_void;
pub type HMENU = *mut c_void;
pub type HICON = *mut c_void;
pub type HCURSOR = *mut c_void;
pub type HBRUSH = *mut c_void;
pub type HBITMAP = *mut c_void;
pub type HGDIOBJ = *mut c_void;
pub type HKEY = *mut c_void;
pub type LSTATUS = i32;
pub type HANDLE = *mut c_void;
pub type HMODULE = *mut c_void;
pub type WNDPROC = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;
pub type TIMERPROC = Option<unsafe extern "system" fn(HWND, u32, usize, u32)>;
pub type HOOKPROC = Option<unsafe extern "system" fn(i32, WPARAM, LPARAM) -> LRESULT>;
pub type HHOOK = *mut c_void;

// ---------------------------------------------------------------------------
// Estructuras
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SIZE {
    pub cx: i32,
    pub cy: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct FILETIME {
    pub dwLowDateTime: u32,
    pub dwHighDateTime: u32,
}

#[repr(C)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: u32,
    pub wParam: WPARAM,
    pub lParam: LPARAM,
    pub time: u32,
    pub pt: POINT,
    pub lPrivate: u32,
}

#[repr(C)]
pub struct WNDCLASSEXW {
    pub cbSize: u32,
    pub style: u32,
    pub lpfnWndProc: Option<WNDPROC>,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HINSTANCE,
    pub hIcon: HICON,
    pub hCursor: HCURSOR,
    pub hbrBackground: HBRUSH,
    pub lpszMenuName: *const u16,
    pub lpszClassName: *const u16,
    pub hIconSm: HICON,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct BITMAPINFOHEADER {
    pub biSize: u32,
    pub biWidth: i32,
    pub biHeight: i32,
    pub biPlanes: u16,
    pub biBitCount: u16,
    pub biCompression: u32,
    pub biSizeImage: u32,
    pub biXPelsPerMeter: i32,
    pub biYPelsPerMeter: i32,
    pub biClrUsed: u32,
    pub biClrImportant: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RGBQUAD {
    pub rgbBlue: u8,
    pub rgbGreen: u8,
    pub rgbRed: u8,
    pub rgbReserved: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct BITMAPINFO {
    pub bmiHeader: BITMAPINFOHEADER,
    pub bmiColors: [RGBQUAD; 1],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct BLENDFUNCTION {
    pub BlendOp: u8,
    pub BlendFlags: u8,
    pub SourceConstantAlpha: u8,
    pub AlphaFormat: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct MEMORYSTATUSEX {
    pub dwLength: u32,
    pub dwMemoryLoad: u32,
    pub ullTotalPhys: u64,
    pub ullAvailPhys: u64,
    pub ullTotalPageFile: u64,
    pub ullAvailPageFile: u64,
    pub ullTotalVirtual: u64,
    pub ullAvailVirtual: u64,
    pub ullAvailExtendedVirtual: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SYSTEM_POWER_STATUS {
    pub ACLineStatus: u8,
    pub BatteryFlag: u8,
    pub BatteryLifePercent: u8,
    pub SystemStatusFlag: u8,
    pub BatteryLifeTime: u32,
    pub BatteryFullLifeTime: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct MSLLHOOKSTRUCT {
    pub pt: POINT,
    pub mouseData: u32,
    pub flags: u32,
    pub time: u32,
    pub dwExtraInfo: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NOTIFYICONDATAW {
    pub cbSize: u32,
    pub hWnd: HWND,
    pub uID: u32,
    pub uFlags: u32,
    pub uCallbackMessage: u32,
    pub hIcon: HICON,
    pub szTip: [u16; 128],
    pub dwState: u32,
    pub dwStateMask: u32,
    pub szInfo: [u16; 256],
    pub uVersion: u32,
    pub szInfoTitle: [u16; 64],
    pub dwInfoFlags: u32,
    pub guidItem: [u8; 16],
    pub hBalloonIcon: HICON,
}

// --- PDH (contadores de rendimiento) ---------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub union PDH_FMT_COUNTERVALUE_0 {
    pub longValue: i32,
    pub doubleValue: f64,
    pub largeValue: i64,
    pub pointerValue: *mut c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PDH_FMT_COUNTERVALUE {
    pub CStatus: u32,
    pub value: PDH_FMT_COUNTERVALUE_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PDH_FMT_COUNTERVALUE_ITEM_W {
    pub szName: *mut u16,
    pub FmtValue: PDH_FMT_COUNTERVALUE,
}

// --- IP Helper: tabla de interfaces ----------------------------------------

/// Prefijo de `MIB_IF_ROW2` con los campos que necesitamos.
/// El layout coincide byte a byte con el de Windows SDK (iptypes.h).
#[repr(C)]
pub struct MIB_IF_ROW2 {
    pub InterfaceLuid: u64,
    pub InterfaceIndex: u32,
    pub InterfaceGuid: [u8; 16],
    pub Alias: [u16; 257],
    pub Description: [u16; 257],
    pub PhysicalAddressLength: u32,
    pub PhysicalAddress: [u8; 32],
    pub PermanentPhysicalAddress: [u8; 32],
    pub Mtu: u32,
    pub Type: i32,
    pub TunnelType: i32,
    pub MediaType: i32,
    pub PhysicalMediumType: i32,
    pub AccessType: i32,
    pub DirectionType: i32,
    pub InterfaceAndOperStatusFlags: u8,
    pub OperStatus: i32,
    pub AdminStatus: i32,
    pub MediaConnectState: i32,
    pub NetworkGuid: [u8; 16],
    pub ConnectionType: i32,
    pub TransmitLinkSpeed: u64,
    pub ReceiveLinkSpeed: u64,
    pub InOctets: u64,
    pub InUcastPkts: u64,
    pub InNUcastPkts: u64,
    pub InDiscards: u64,
    pub InErrors: u64,
    pub InUnknownProtos: u64,
    pub InUcastOctets: u64,
    pub InMulticastOctets: u64,
    pub InBroadcastOctets: u64,
    pub OutOctets: u64,
    pub OutUcastOctets: u64,
    pub OutMulticastOctets: u64,
    pub OutBroadcastOctets: u64,
    pub OutDiscards: u64,
    pub OutErrors: u64,
    pub OutUcastPkts: u64,
    pub OutNUcastPkts: u64,
    pub OutQLen: u64,
}

#[repr(C)]
pub struct MIB_IF_TABLE2 {
    pub NumEntries: u32,
    pub Table: [MIB_IF_ROW2; 1],
}

// ---------------------------------------------------------------------------
// Constantes
// ---------------------------------------------------------------------------

pub const WS_POPUP: u32 = 0x8000_0000;
pub const WS_EX_TOPMOST: u32 = 0x0000_0008;
pub const WS_EX_TRANSPARENT: u32 = 0x0000_0020;
pub const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
pub const WS_EX_LAYERED: u32 = 0x0008_0000;
pub const WS_EX_NOACTIVATE: u32 = 0x0800_0000;

pub const GWL_EXSTYLE: i32 = -20;

pub const SW_SHOWNOACTIVATE: i32 = 4;

pub const SWP_NOSIZE: u32 = 0x0001;
pub const SWP_NOMOVE: u32 = 0x0002;
pub const SWP_NOZORDER: u32 = 0x0004;
pub const SWP_NOACTIVATE: u32 = 0x0010;
pub const SWP_FRAMECHANGED: u32 = 0x0020;

pub const HWND_TOPMOST: HWND = -1isize as HWND;
pub const HWND_NOTOPMOST: HWND = -2isize as HWND;

pub const WM_NULL: u32 = 0x0000;
pub const WM_CREATE: u32 = 0x0001;
pub const WM_DESTROY: u32 = 0x0002;
pub const WM_CLOSE: u32 = 0x0010;
pub const WM_QUIT: u32 = 0x0012;
pub const WM_SETTINGCHANGE: u32 = 0x001A;
pub const WM_DISPLAYCHANGE: u32 = 0x007E;
pub const WM_NCLBUTTONDOWN: u32 = 0x00A1;
pub const WM_TIMER: u32 = 0x0113;
pub const WM_MOUSEWHEEL: u32 = 0x020A;
pub const WM_EXITSIZEMOVE: u32 = 0x0232;
pub const WM_DPICHANGED: u32 = 0x02E0;
pub const WM_HOTKEY: u32 = 0x0312;
pub const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_RBUTTONDOWN: u32 = 0x0204;
pub const WM_LBUTTONDOWN: u32 = 0x0201;

/// Mensaje propio: abrir el menú contextual aunque el «clic a través» esté
/// activo (lo envía el gancho de ratón al detectar clic derecho encima).
pub const WM_WIDGET_MENU: u32 = 0x8000 + 3;

pub const WH_MOUSE_LL: i32 = 14;
pub const HC_ACTION: i32 = 0;
pub const LLMHF_INJECTED: u32 = 0x0000_0001;

pub const HTCAPTION: usize = 2;

pub const MF_STRING: u32 = 0x0000;
pub const MF_POPUP: u32 = 0x0010;
pub const MF_GRAYED: u32 = 0x0001;
pub const MF_CHECKED: u32 = 0x0008;
pub const MF_SEPARATOR: u32 = 0x0800;

pub const MK_SHIFT: u32 = 0x0004;

pub const TPM_RIGHTBUTTON: u32 = 0x0002;
pub const TPM_RETURNCMD: u32 = 0x0100;
pub const TPM_TOPALIGN: u32 = 0x0000;
pub const TPM_LEFTALIGN: u32 = 0x0000;

pub const MOD_ALT: u32 = 0x0001;
pub const MOD_CONTROL: u32 = 0x0002;
pub const MOD_SHIFT: u32 = 0x0004;
pub const MOD_NOREPEAT: u32 = 0x4000;

/// Mensaje propio: otra instancia recién lanzada pide recuperar el widget.
pub const WM_RECOVER: u32 = 0x8000 + 1;

pub const IDC_ARROW: usize = 32512;
pub const IDI_APPLICATION: usize = 32512;

// --- Bandeja del sistema (icono junto al reloj) ------------------------------

pub const WM_TRAY: u32 = 0x8000 + 2;
pub const TRAY_ICON_ID: u32 = 1;

pub const WM_CONTEXTMENU: u32 = 0x007B;
pub const WM_LBUTTONDBLCLK: u32 = 0x0203;

pub const NIM_ADD: u32 = 0;
pub const NIM_MODIFY: u32 = 1;
pub const NIM_DELETE: u32 = 2;
pub const NIF_MESSAGE: u32 = 1;
pub const NIF_ICON: u32 = 2;
pub const NIF_TIP: u32 = 4;
pub const NIF_INFO: u32 = 16;
pub const NIIF_INFO: u32 = 1;
pub const NIIF_NOSOUND: u32 = 0x10;

pub const SM_XVIRTUALSCREEN: i32 = 76;
pub const SM_YVIRTUALSCREEN: i32 = 77;
pub const SM_CXVIRTUALSCREEN: i32 = 78;
pub const SM_CYVIRTUALSCREEN: i32 = 79;
pub const SM_CXICON: i32 = 11;
pub const SM_CYICON: i32 = 12;
pub const SM_CXSMICON: i32 = 49;
pub const SM_CYSMICON: i32 = 50;
pub const IMAGE_ICON: u32 = 1;
pub const LR_DEFAULTCOLOR: u32 = 0;

pub const SPI_GETWORKAREA: u32 = 0x0030;

pub const DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2: *mut c_void = -4isize as *mut c_void;

pub const BI_RGB: u32 = 0;
pub const DIB_RGB_COLORS: u32 = 0;

pub const AC_SRC_OVER: u8 = 0;
pub const AC_SRC_ALPHA: u8 = 1;
pub const ULW_ALPHA: u32 = 2;

// --- Registro de Windows ----------------------------------------------------

pub const HKEY_CURRENT_USER: HKEY = 0x8000_0001usize as HKEY;
pub const KEY_QUERY_VALUE: u32 = 0x0001;
pub const KEY_SET_VALUE: u32 = 0x0002;
pub const ERROR_SUCCESS: LSTATUS = 0;
pub const ERROR_FILE_NOT_FOUND: LSTATUS = 2;
pub const REG_SZ: u32 = 1;

// --- PDH --------------------------------------------------------------------

pub const PDH_FMT_DOUBLE: u32 = 0x0000_0200;
pub const PDH_FMT_NOCAP100: u32 = 0x0000_8000;
pub const PDH_MORE_DATA: u32 = 0x8000_07D2;

// --- Interfaces de red -------------------------------------------------------

pub const IF_TYPE_SOFTWARE_LOOPBACK: i32 = 24;
pub const IF_TYPE_TUNNEL: i32 = 131;
pub const IF_OPER_STATUS_UP: i32 = 1;

// ---------------------------------------------------------------------------
// DLL: kernel32
// ---------------------------------------------------------------------------

#[link(name = "kernel32")]
unsafe extern "system" {
    pub fn GetModuleHandleW(lpModuleName: *const u16) -> HINSTANCE;
    pub fn LoadLibraryW(lpLibFileName: *const u16) -> HMODULE;
    pub fn GetProcAddress(hModule: HMODULE, lpProcName: *const u8) -> *const c_void;
    pub fn GetSystemTimes(
        lpIdleTime: *mut FILETIME,
        lpKernelTime: *mut FILETIME,
        lpUserTime: *mut FILETIME,
    ) -> BOOL;
    pub fn GlobalMemoryStatusEx(lpBuffer: *mut MEMORYSTATUSEX) -> BOOL;
    pub fn GetSystemPowerStatus(lpSystemPowerStatus: *mut SYSTEM_POWER_STATUS) -> BOOL;
}

// ---------------------------------------------------------------------------
// DLL: user32
// ---------------------------------------------------------------------------

#[link(name = "user32")]
unsafe extern "system" {
    pub fn RegisterClassExW(lpWndClass: *const WNDCLASSEXW) -> u16;
    pub fn CreateWindowExW(
        dwExStyle: u32,
        lpClassName: *const u16,
        lpWindowName: *const u16,
        dwStyle: u32,
        X: i32,
        Y: i32,
        nWidth: i32,
        nHeight: i32,
        hWndParent: HWND,
        hMenu: HMENU,
        hInstance: HINSTANCE,
        lpParam: *mut c_void,
    ) -> HWND;
    pub fn DefWindowProcW(hWnd: HWND, Msg: u32, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn DestroyWindow(hWnd: HWND) -> BOOL;
    pub fn ShowWindow(hWnd: HWND, nCmdShow: i32) -> BOOL;
    pub fn GetMessageW(lpMsg: *mut MSG, hWnd: HWND, wMsgFilterMin: u32, wMsgFilterMax: u32) -> BOOL;
    pub fn TranslateMessage(lpMsg: *const MSG) -> BOOL;
    pub fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
    pub fn PostQuitMessage(nExitCode: i32);
    pub fn PostMessageW(hWnd: HWND, Msg: u32, wParam: WPARAM, lParam: LPARAM) -> BOOL;
    pub fn SendMessageW(hWnd: HWND, Msg: u32, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn SetTimer(
        hWnd: HWND,
        nIDEvent: usize,
        uElapse: u32,
        lpTimerFunc: TIMERPROC,
    ) -> usize;
    pub fn KillTimer(hWnd: HWND, uIDEvent: usize) -> BOOL;
    pub fn SetWindowPos(
        hWnd: HWND,
        hWndInsertAfter: HWND,
        X: i32,
        Y: i32,
        cx: i32,
        cy: i32,
        uFlags: u32,
    ) -> BOOL;
    pub fn GetWindowRect(hWnd: HWND, lpRect: *mut RECT) -> BOOL;
    pub fn SetWindowLongPtrW(hWnd: HWND, nIndex: i32, dwNewLong: isize) -> isize;
    pub fn GetWindowLongPtrW(hWnd: HWND, nIndex: i32) -> isize;
    pub fn GetCursorPos(lpPoint: *mut POINT) -> BOOL;
    pub fn LoadCursorW(hInstance: HINSTANCE, lpCursorName: *const u16) -> HCURSOR;
    pub fn RegisterHotKey(hWnd: HWND, id: i32, fsModifiers: u32, vk: u32) -> BOOL;
    pub fn UnregisterHotKey(hWnd: HWND, id: i32) -> BOOL;
    pub fn FindWindowW(lpClassName: *const u16, lpWindowName: *const u16) -> HWND;
    pub fn LoadIconW(hInstance: HINSTANCE, lpIconName: *const u16) -> HICON;
    pub fn LoadImageW(
        hInst: HINSTANCE,
        name: *const u16,
        type_: u32,
        cx: i32,
        cy: i32,
        fuLoad: u32,
    ) -> HANDLE;
    pub fn RegisterWindowMessageW(lpString: *const u16) -> u32;
    pub fn SetWindowsHookExW(
        idHook: i32,
        lpfn: HOOKPROC,
        hmod: HINSTANCE,
        dwThreadId: u32,
    ) -> HHOOK;
    pub fn UnhookWindowsHookEx(hhk: HHOOK) -> BOOL;
    pub fn CallNextHookEx(hhk: HHOOK, nCode: i32, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn CreatePopupMenu() -> HMENU;
    pub fn AppendMenuW(
        hMenu: HMENU,
        uFlags: u32,
        uIDNewItem: usize,
        lpNewItem: *const u16,
    ) -> BOOL;
    pub fn TrackPopupMenuEx(
        hmenu: HMENU,
        fuFlags: u32,
        x: i32,
        y: i32,
        hwnd: HWND,
        lptpm: *const c_void,
    ) -> BOOL;
    pub fn DestroyMenu(hMenu: HMENU) -> BOOL;
    pub fn SetForegroundWindow(hWnd: HWND) -> BOOL;
    pub fn ReleaseCapture() -> BOOL;
    pub fn GetSystemMetrics(nIndex: i32) -> i32;
    pub fn SystemParametersInfoW(
        uiAction: u32,
        uiParam: u32,
        pvParam: *mut c_void,
        fWinIni: u32,
    ) -> BOOL;
    pub fn SetProcessDpiAwarenessContext(value: *mut c_void) -> BOOL;
    pub fn GetDpiForWindow(hWnd: HWND) -> UINT;
    pub fn GetDpiForSystem() -> UINT;
    pub fn UpdateLayeredWindow(
        hWnd: HWND,
        hdcDst: HDC,
        pptDst: *const POINT,
        psize: *const SIZE,
        hdcSrc: HDC,
        pptSrc: *const POINT,
        crKey: u32,
        pblend: *const BLENDFUNCTION,
        dwFlags: u32,
    ) -> BOOL;
}

// ---------------------------------------------------------------------------
// DLL: gdi32
// ---------------------------------------------------------------------------

#[link(name = "gdi32")]
unsafe extern "system" {
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC;
    pub fn DeleteDC(hdc: HDC) -> BOOL;
    pub fn CreateDIBSection(
        hdc: HDC,
        pbmi: *const BITMAPINFO,
        usage: u32,
        ppvBits: *mut *mut c_void,
        hSection: HANDLE,
        offset: u32,
    ) -> HBITMAP;
    pub fn SelectObject(hdc: HDC, h: HGDIOBJ) -> HGDIOBJ;
    pub fn DeleteObject(ho: HGDIOBJ) -> BOOL;
    pub fn GetDC(hWnd: HWND) -> HDC;
    pub fn ReleaseDC(hWnd: HWND, hDC: HDC) -> i32;
}

// ---------------------------------------------------------------------------
// Carga dinámica de DLLs opcionales (gdiplus.dll, pdh.dll)
// ---------------------------------------------------------------------------

/// Genera una tabla de funciones cargadas con `LoadLibraryW` + `GetProcAddress`,
/// junto con funciones envoltorio con el mismo nombre que los símbolos de la
/// DLL. Así no hacen falta bibliotecas de importación (`.lib` / `.a`) y el
/// proyecto enlaza igual con el toolchain GNU que con MSVC.
macro_rules! define_api {
    ($struct_name:ident, $dll:literal, $static_name:ident, $getter:ident, {
        $($name:ident($($arg:ident: $ty:ty),*) -> $ret:ty;)*
    }) => {
        struct $struct_name {
            $($name: unsafe extern "system" fn($($ty),*) -> $ret,)*
        }

        static $static_name: ::std::sync::OnceLock<Option<$struct_name>> = ::std::sync::OnceLock::new();

        fn $getter() -> Option<&'static $struct_name> {
            $static_name
                .get_or_init(|| unsafe {
                    let module = $crate::ffi::LoadLibraryW($crate::ffi::wide($dll).as_ptr());
                    if module.is_null() {
                        return None;
                    }
                    $(
                        let $name = {
                            let p = $crate::ffi::GetProcAddress(
                                module,
                                concat!(stringify!($name), "\0").as_ptr() as *const u8,
                            );
                            if p.is_null() {
                                return None;
                            }
                            ::core::mem::transmute::<
                                *const ::core::ffi::c_void,
                                unsafe extern "system" fn($($ty),*) -> $ret,
                            >(p)
                        };
                    )*
                    Some($struct_name { $($name,)* })
                })
                .as_ref()
        }

        $(
            pub unsafe fn $name($($arg: $ty),*) -> $ret {
                match $getter() {
                    Some(a) => (a.$name)($($arg),*),
                    None => panic!(concat!("no se pudo cargar ", stringify!($name), " de ", $dll)),
                }
            }
        )*
    };
}

pub(crate) use define_api;

// ---------------------------------------------------------------------------
// DLL: iphlpapi (tráfico de red)
// ---------------------------------------------------------------------------

#[link(name = "iphlpapi")]
unsafe extern "system" {
    pub fn GetIfTable2(Table: *mut *mut MIB_IF_TABLE2) -> u32;
    pub fn FreeMibTable(Memory: *const c_void);
}

// ---------------------------------------------------------------------------
// DLL: pdh (Contadores de rendimiento)
// ---------------------------------------------------------------------------

define_api!(PdhApi, "pdh.dll", PDH_API, pdh_api, {
    PdhOpenQueryW(szDataSource: *const u16, dwUserData: usize, phQuery: *mut *mut c_void) -> u32;
    PdhAddEnglishCounterW(hQuery: *mut c_void, szFullCounterPath: *const u16, dwUserData: usize, phCounter: *mut *mut c_void) -> u32;
    PdhCollectQueryData(hQuery: *mut c_void) -> u32;
    PdhGetFormattedCounterArrayW(hCounter: *mut c_void, dwFormat: u32, lpdwBufferSize: *mut u32, lpdwItemCount: *mut u32, ItemBuffer: *mut PDH_FMT_COUNTERVALUE_ITEM_W) -> u32;
    PdhCloseQuery(hQuery: *mut c_void) -> u32;
});

// ---------------------------------------------------------------------------
// DLL: shell32 (icono en la bandeja del sistema)
// ---------------------------------------------------------------------------

define_api!(ShellApi, "shell32.dll", SHELL_API, shell_api, {
    Shell_NotifyIconW(dwMessage: u32, lpData: *const NOTIFYICONDATAW) -> BOOL;
});

// ---------------------------------------------------------------------------
// DLL: advapi32 (inicio con Windows)
// ---------------------------------------------------------------------------

#[link(name = "advapi32")]
unsafe extern "system" {
    pub fn RegOpenKeyExW(
        hKey: HKEY,
        lpSubKey: *const u16,
        ulOptions: u32,
        samDesired: u32,
        phkResult: *mut HKEY,
    ) -> LSTATUS;
    pub fn RegQueryValueExW(
        hKey: HKEY,
        lpValueName: *const u16,
        lpReserved: *mut u32,
        lpType: *mut u32,
        lpData: *mut u8,
        lpcbData: *mut u32,
    ) -> LSTATUS;
    pub fn RegSetValueExW(
        hKey: HKEY,
        lpValueName: *const u16,
        Reserved: u32,
        dwType: u32,
        lpData: *const u8,
        cbData: u32,
    ) -> LSTATUS;
    pub fn RegDeleteValueW(hKey: HKEY, lpValueName: *const u16) -> LSTATUS;
    pub fn RegCloseKey(hKey: HKEY) -> LSTATUS;
}

/// Convierte un `&str` en una cadena UTF-16 terminada en cero.
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(core::iter::once(0)).collect()
}

/// Rectángulo del área de trabajo del monitor principal (sin barra de tareas).
pub unsafe fn work_area() -> RECT {
    let mut r = RECT::default();
    if SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut r as *mut RECT as *mut c_void, 0) == 0 {
        r.left = 0;
        r.top = 0;
        r.right = GetSystemMetrics(0);
        r.bottom = GetSystemMetrics(1);
    }
    r
}

#[cfg(test)]
mod layout_tests {
    use super::*;

    /// Comprueba que las estructuras copiadas a mano coinciden con el layout
    /// real de Windows de 64 bits (el objetivo del proyecto).
    #[test]
    fn struct_layouts_match_windows_x64() {
        assert_eq!(core::mem::size_of::<MIB_IF_ROW2>(), 1352);
        assert_eq!(core::mem::offset_of!(MIB_IF_ROW2, InOctets), 1208);
        assert_eq!(core::mem::offset_of!(MIB_IF_ROW2, OutOctets), 1280);
        assert_eq!(core::mem::offset_of!(MIB_IF_ROW2, OutQLen), 1344);
        assert_eq!(core::mem::offset_of!(MIB_IF_TABLE2, Table), 8);
        assert_eq!(core::mem::size_of::<MSLLHOOKSTRUCT>(), 32);
        assert_eq!(core::mem::offset_of!(MSLLHOOKSTRUCT, flags), 12);
        assert_eq!(core::mem::size_of::<NOTIFYICONDATAW>(), 976);
        assert_eq!(core::mem::offset_of!(NOTIFYICONDATAW, hIcon), 32);
        assert_eq!(core::mem::offset_of!(NOTIFYICONDATAW, szTip), 40);
        assert_eq!(core::mem::offset_of!(NOTIFYICONDATAW, szInfo), 304);
        assert_eq!(core::mem::offset_of!(NOTIFYICONDATAW, uVersion), 816);
        assert_eq!(core::mem::offset_of!(NOTIFYICONDATAW, szInfoTitle), 820);
        assert_eq!(core::mem::offset_of!(NOTIFYICONDATAW, hBalloonIcon), 968);
        assert_eq!(core::mem::size_of::<PDH_FMT_COUNTERVALUE>(), 16);
        assert_eq!(core::mem::size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>(), 24);
        assert_eq!(core::mem::size_of::<MEMORYSTATUSEX>(), 64);
        assert_eq!(core::mem::size_of::<MSG>(), 48);
        assert_eq!(core::mem::size_of::<WNDCLASSEXW>(), 80);
        assert_eq!(core::mem::size_of::<SYSTEM_POWER_STATUS>(), 12);
        assert_eq!(core::mem::size_of::<BLENDFUNCTION>(), 4);
        assert_eq!(core::mem::size_of::<BITMAPINFO>(), 44);
        assert_eq!(core::mem::size_of::<RECT>(), 16);
        assert_eq!(core::mem::size_of::<POINT>(), 8);
        assert_eq!(core::mem::size_of::<SIZE>(), 8);
    }
}
