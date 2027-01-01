use adm_desktop_core::helpers::settings::CANONICAL_BROWSERS;
use adm_ipc::{AppSettings, MessageBody};
use ironside_core::component::WidgetNode;
use ironside_core::style::FlexAlign;
use ironside_reactivity::Signal;
use ironside_widget::{Switch, current_theme_tokens};

use crate::context::AppCtx;
use crate::ui::kit::{
    body_text, card, hstack, muted_text, primary_button, status_badge, subtle_button, title_text,
    vstack,
};

pub fn diagnostics_tab_node(ctx: &AppCtx, draft: &Signal<AppSettings>) -> WidgetNode {
    let st = ctx.state.get();
    let ss = ctx.strings().settings;
    let tokens = current_theme_tokens();
    let d = draft.get();

    let ipc_ref = ctx.ipc.clone();
    let auto_sig = Signal::new(d.autostart_enabled);
    let d_auto = draft.clone();
    let ipc_auto = ctx.ipc.clone();

    let mut health_items = vec![hstack(
        vec![
            title_text(ss.sec_health, 13.5),
            subtle_button(ss.btn_refresh, move || {
                ipc_ref.send(MessageBody::GetDiagnostics);
            }),
        ],
        8.0,
        FlexAlign::SpaceBetween,
    )];

    if let Some(ref diag) = st.diagnostics {
        health_items.push(hstack(
            vec![
                status_badge(
                    format!("{}: {}", ss.diag_daemon, diag.daemon_version),
                    if diag.daemon_ok {
                        tokens.status_success
                    } else {
                        tokens.status_danger
                    },
                ),
                status_badge(
                    format!(
                        "{}: {}",
                        ss.diag_ffmpeg,
                        if diag.ffmpeg_available {
                            ss.diag_ok
                        } else {
                            ss.diag_missing
                        }
                    ),
                    if diag.ffmpeg_available {
                        tokens.status_success
                    } else {
                        tokens.status_warning
                    },
                ),
            ],
            8.0,
            FlexAlign::Start,
        ));
    }

    health_items.push(muted_text(format!(
        "{}: {} ({})",
        ss.diag_data_dir,
        adm_platform::data_dir().display(),
        if st.connection.portable_mode {
            ss.diag_portable
        } else {
            ss.diag_standard
        }
    )));

    health_items.push(WidgetNode::component(
        Switch::new(ss.lbl_autostart, auto_sig).on_change(move |enabled| {
            let mut n = d_auto.get();
            n.autostart_enabled = enabled;
            d_auto.set(n);
            ipc_auto.send(MessageBody::SetAutostart { enabled });
        }),
    ));

    let ipc_all = ctx.ipc.clone();
    let ext_id = d.chrome_extension_id.clone();
    let mut browser_rows = vec![
        hstack(
            vec![
                title_text(ss.sec_browsers, 13.0),
                primary_button(ss.btn_install_all, move || {
                    ipc_all.send(MessageBody::InstallNativeHost {
                        browser: "all".into(),
                        extension_id: (!ext_id.trim().is_empty()).then_some(ext_id.clone()),
                    });
                }),
            ],
            8.0,
            FlexAlign::SpaceBetween,
        ),
        muted_text(ss.sec_browsers_desc),
    ];

    for &browser in CANONICAL_BROWSERS {
        let installed = st
            .diagnostics
            .as_ref()
            .and_then(|dg| dg.native_hosts.iter().find(|h| h.browser == browser))
            .is_some_and(|h| h.installed);
        let ipc_b = ctx.ipc.clone();
        let bname = browser.to_string();
        let eid = d.chrome_extension_id.clone();
        browser_rows.push(hstack(
            vec![
                body_text(format!(
                    "{browser} — {}",
                    if installed {
                        ss.browser_installed
                    } else {
                        ss.browser_not_installed
                    }
                )),
                subtle_button(
                    if installed {
                        ss.btn_uninstall
                    } else {
                        ss.btn_install
                    },
                    move || {
                        if installed {
                            ipc_b.send(MessageBody::UninstallNativeHost {
                                browser: bname.clone(),
                            });
                        } else {
                            ipc_b.send(MessageBody::InstallNativeHost {
                                browser: bname.clone(),
                                extension_id: (!eid.trim().is_empty()).then_some(eid.clone()),
                            });
                        }
                    },
                ),
            ],
            8.0,
            FlexAlign::SpaceBetween,
        ));
    }

    vstack(vec![card(health_items, 8.0), card(browser_rows, 6.0)], 10.0)
}
