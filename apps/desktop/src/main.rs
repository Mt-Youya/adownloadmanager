#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use adm_desktop::app::App;
use adm_desktop::bootstrap::{
    acquire_single_instance_or_focus, ensure_daemon_auto_launched, init_portable_mode, DesktopCli,
    DesktopLaunchContext,
};
use adm_desktop::i18n::{tr, Language};
use clap::Parser;
use dioxus::desktop::{Config, LogicalSize, WindowBuilder, WindowCloseBehaviour};
use std::io::Write;
use tracing::{error, info, warn};

fn install_panic_logger() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let payload = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| (*s).to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "<non-string panic payload>".to_string());
        let location = info
            .location()
            .map(|loc| format!("{}:{}:{}", loc.file(), loc.line(), loc.column()))
            .unwrap_or_else(|| "<unknown location>".to_string());
        let thread = std::thread::current();
        let thread_name = thread.name().unwrap_or("<unnamed>");
        let epoch_secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or_default();
        let entry = format!(
            "[{epoch_secs}] thread '{thread_name}' panicked at {location}: {payload}\n{}\n",
            std::backtrace::Backtrace::force_capture()
        );
        eprintln!("{entry}");
        let dir = adm_platform::data_dir();
        if std::fs::create_dir_all(&dir).is_ok() {
            if let Ok(mut file) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(dir.join("desktop-panic.log"))
            {
                let _ = file.write_all(entry.as_bytes());
            }
        }
        default_hook(info);
    }));
}

fn main() {
    tracing_subscriber::fmt()
        .log_internal_errors(false)
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .init();

    // 1. Parse CLI and configure Portable Mode (`--data-dir`) before touching locks or prefs.
    let cli = DesktopCli::parse();
    init_portable_mode(&cli);
    install_panic_logger();

    // 2. Enforce single desktop instance; hand off FocusGui to existing window if already running.
    let _instance_lock = match acquire_single_instance_or_focus(cli.port) {
        Ok(Some(lock)) => lock,
        Ok(None) => return,
        Err(e) => {
            error!(error = %e, "failed to acquire adm-desktop single-instance lock");
            std::process::exit(1);
        }
    };
    if let Err(error) = adm_platform::clear_daemon_stopped_by_user() {
        warn!(%error, "failed to clear daemon stop marker before launch");
    }

    // 3. Auto-launch sibling `adm-daemon` in background when not already reachable.
    ensure_daemon_auto_launched(cli.port);

    // 4. Prepare launch context & Dioxus 0.7 Desktop window configuration.
    let launch_ctx = DesktopLaunchContext::from_cli(&cli);
    let initial_lang = Language::from_code(&launch_ctx.initial_prefs.language);
    let s = tr(initial_lang);
    let title = format!("{} — {}", s.app_name, s.app_subtitle);

    let window = WindowBuilder::new()
        .with_title(title)
        .with_inner_size(LogicalSize::new(1240.0, 760.0))
        .with_min_inner_size(LogicalSize::new(920.0, 600.0));

    let mut desktop_cfg = Config::new()
        // ADM uses the tray-icon menu; Dioxus's default menu is unused and its
        // Windows subclass keeps a raw pointer to a moved menu.
        .with_menu(None::<dioxus::desktop::muda::Menu>)
        .with_icon(adm_desktop::window_icon::build_window_icon().expect("valid ADM window icon"))
        .with_window(window)
        .with_close_behaviour(WindowCloseBehaviour::WindowHides)
        .with_tray_icon_show_window_on_click(false);

    if launch_ctx.portable_mode {
        desktop_cfg = desktop_cfg.with_data_directory(launch_ctx.data_dir.join("webview"));
    }

    info!(
        ws_port = launch_ctx.ws_port,
        portable = launch_ctx.portable_mode,
        data_dir = %launch_ctx.data_dir.display(),
        "launching adm-desktop (Dioxus 0.7 Desktop)"
    );

    dioxus::LaunchBuilder::desktop()
        .with_cfg(desktop_cfg)
        .with_context(launch_ctx)
        .launch(App);
}
