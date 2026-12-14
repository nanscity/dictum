// Modified by Nandu Krishnan, 2026-12-14, English localisation.
pub mod canvas;
pub mod import;
pub mod overlay;
pub mod settings;
pub mod tray;

/// Custom Win32 application messages (`WM_APP + N` range).
pub const WM_APP_TRAY_CALLBACK: u32 = ::windows::Win32::UI::WindowsAndMessaging::WM_APP + 1;
pub const WM_APP_COORDINATOR_WAKE: u32 = ::windows::Win32::UI::WindowsAndMessaging::WM_APP + 2;
pub const WM_APP_SHOW_SETTINGS: u32 = ::windows::Win32::UI::WindowsAndMessaging::WM_APP + 3;
pub const WM_APP_TRAY_POSTED: u32 = ::windows::Win32::UI::WindowsAndMessaging::WM_APP + 4;
pub const WM_APP_SHOW_SETTINGS_POSTED: u32 =
    ::windows::Win32::UI::WindowsAndMessaging::WM_APP + 5;
