pub mod app;
pub mod clipboard_monitor;
pub mod components;
pub mod icons;
pub mod ipc_handle;
pub mod styles;
pub mod window_icon;
pub mod window_ops;
pub mod windows;

pub use adm_desktop_core::{
    bootstrap, format, headers, i18n, ipc_client, native_ops, prefs, sound_player, state, tray,
    updater,
};

#[cfg(test)]
mod app_tests;

#[cfg(test)]
mod property_tests;
