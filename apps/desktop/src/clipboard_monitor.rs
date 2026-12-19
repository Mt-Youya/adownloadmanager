use tokio::sync::watch;

use crate::app::IpcHandle;
use crate::state::DesktopState;

pub use adm_desktop_core::clipboard_monitor::{
    extract_url_extension, is_excluded_url, matches_url_wildcard, ClipboardFilter,
    DEFAULT_CLIPBOARD_POLL_INTERVAL, DEFAULT_MAX_SEEN_CLIPBOARD_URLS,
};

/// Background async task polling the OS clipboard when `settings.clipboard_monitor_enabled == true`.
pub async fn run_clipboard_monitor_loop(
    state_rx: watch::Receiver<DesktopState>,
    ipc: IpcHandle,
) {
    adm_desktop_core::clipboard_monitor::run_clipboard_monitor_loop(state_rx, move |msg| {
        ipc.send(msg);
    })
    .await;
}
