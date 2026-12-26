//! Top navigation & global quick-action bar.

use std::sync::Arc;

use adm_desktop_core::prefs::ThemeMode;
use adm_desktop_core::state::{ActiveDialog, ActiveView, BatchIoTab};
use adm_ipc::MessageBody;
use ironside_core::component::WidgetNode;
use ironside_core::geometry::Insets;
use ironside_core::style::{
    Border, BorderStyle, FlexAlign, FlexDirection, FlexLayout, LayoutMode, Style,
};
use ironside_core::text::TextEditor;
use ironside_reactivity::Signal;
use ironside_widget::{TextInput, current_theme_tokens};

use crate::context::AppCtx;
use crate::icons::{IconId, icon_node};
use crate::ui::kit::{hstack, primary_button, status_badge, subtle_button, title_text};

pub fn top_bar_node(ctx: &AppCtx, search_editor: &Signal<TextEditor>) -> WidgetNode {
    let st = ctx.state.get();
    let s = ctx.strings();
    let tokens = current_theme_tokens();

    let ctx_side = ctx.clone();
    let ctx_add = ctx.clone();
    let ctx_media = ctx.clone();
    let ctx_batch = ctx.clone();
    let ctx_clip = ctx.clone();
    let ctx_pause = ctx.clone();
    let ctx_lim = ctx.clone();
    let ctx_theme = ctx.clone();
    let ctx_lang = ctx.clone();
    let ctx_set = ctx.clone();

    let theme_icon = match st.ui.theme {
        ThemeMode::Light => IconId::Sun,
        ThemeMode::Dark => IconId::Moon,
        ThemeMode::System => IconId::Monitor,
    };
    let theme_label = match st.ui.theme {
        ThemeMode::Light => s.top_bar.theme_light,
        ThemeMode::Dark => s.top_bar.theme_dark,
        ThemeMode::System => s.top_bar.theme_system,
    };
    let limiter_active = st.settings.speed_limiter_enabled;
    let limiter_label = if limiter_active {
        format!(
            "{} ({} KB/s)",
            s.top_bar.limiter_on, st.settings.global_speed_limit_kbps
        )
    } else {
        s.top_bar.limiter_off.to_string()
    };

    let ctx_search = ctx.clone();
    let search_input = WidgetNode::component(
        TextInput::new(search_editor.clone())
            .placeholder(s.top_bar.search_placeholder)
            .clipboard(Arc::clone(&ctx.clipboard))
            .label(s.top_bar.search_placeholder)
            .width(190.0)
            .on_change(move |text| {
                ctx_search.update_state(|st| {
                    st.search_query = text.to_string();
                });
            }),
    );

    let left = hstack(
        vec![
            subtle_button("☰", move || {
                ctx_side.update_state(|st| {
                    st.ui.sidebar_collapsed = !st.ui.sidebar_collapsed;
                });
                ctx_side.save_ui_prefs();
            }),
            icon_node(IconId::ArrowDown, 16.0, tokens.accent_primary),
            title_text(s.app_name, 14.5),
            primary_button(format!("+ {}", s.top_bar.new_download), move || {
                ctx_add.update_state(|st| {
                    st.ui.active_view = ActiveView::Tasks;
                    st.open_dialog(ActiveDialog::AddDownload { initial_url: None });
                });
            }),
            subtle_button(s.top_bar.new_stream, move || {
                ctx_media.update_state(|st| {
                    st.ui.active_view = ActiveView::Tasks;
                    st.open_dialog(ActiveDialog::AddMedia { initial_url: None });
                });
            }),
            subtle_button(s.top_bar.batch_pattern, move || {
                ctx_batch.update_state(|st| {
                    st.open_dialog(ActiveDialog::BatchIo {
                        initial_tab: BatchIoTab::Pattern,
                    });
                });
            }),
            subtle_button(s.top_bar.batch_io, move || {
                ctx_clip.update_state(|st| {
                    st.open_dialog(ActiveDialog::BatchIo {
                        initial_tab: BatchIoTab::Import,
                    });
                });
            }),
            subtle_button(s.batch_io.open_clipboard_btn, {
                let c = ctx.clone();
                move || {
                    c.update_state(|st| st.open_dialog(ActiveDialog::ClipboardImport));
                }
            }),
            subtle_button(s.top_bar.stop_all, move || {
                ctx_pause
                    .ipc
                    .send_and_refresh_tasks(MessageBody::PauseAllTasks);
            }),
        ],
        6.0,
        FlexAlign::Start,
    );

    let right = hstack(
        vec![
            search_input,
            subtle_button(limiter_label, move || {
                let (enabled, limit_kbps) = ctx_lim.update_state(|st| {
                    st.settings.speed_limiter_enabled = !st.settings.speed_limiter_enabled;
                    (
                        st.settings.speed_limiter_enabled,
                        st.settings.global_speed_limit_kbps,
                    )
                });
                ctx_lim.ipc.send(MessageBody::SetGlobalSpeedLimiter {
                    enabled,
                    limit_kbps,
                });
            }),
            hstack(
                vec![
                    icon_node(theme_icon, 14.0, tokens.text_primary),
                    subtle_button(theme_label, move || {
                        ctx_theme.update_state(|st| {
                            st.ui.theme = st.ui.theme.cycle();
                        });
                        ctx_theme.sync_theme_from_state();
                        ctx_theme.save_ui_prefs();
                    }),
                ],
                4.0,
                FlexAlign::Center,
            ),
            subtle_button(st.ui.language.short_label(), move || {
                ctx_lang.update_state(|st| {
                    st.ui.language = st.ui.language.toggle();
                });
                ctx_lang.save_ui_prefs();
            }),
            subtle_button(s.sidebar.nav_settings, move || {
                ctx_set.update_state(|st| {
                    st.ui.active_view = ActiveView::Settings;
                });
            }),
            if st.connection.portable_mode {
                status_badge(s.common.portable_badge, tokens.accent_primary)
            } else {
                WidgetNode::empty()
            },
        ],
        6.0,
        FlexAlign::End,
    );

    hstack(vec![left, right], 8.0, FlexAlign::SpaceBetween).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            main_align: FlexAlign::SpaceBetween,
            cross_align: FlexAlign::Center,
            gap: 8.0,
        })),
        padding: Some(Insets::new(8.0, 12.0, 8.0, 12.0)),
        background_color: Some(tokens.surface_panel),
        border: Some(Border {
            width: 1.0,
            color: tokens.border_normal,
            style: BorderStyle::Solid,
        }),
        ..Style::default()
    })
}
