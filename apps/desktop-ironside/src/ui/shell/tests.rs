use adm_desktop_core::i18n::Language;
use adm_desktop_core::prefs::{ThemeMode, VisualPreset};
use adm_desktop_core::state::{ActiveView, DesktopState};
use adm_desktop_core::updater::{UpdateCheckStatus, UpdateInfo};
use ironside_core::component::{Key, Modifiers};
use ironside_core::geometry::Size;
use ironside_widget::{UiTestHarness, current_theme_tokens};

use crate::context::AppCtx;
use crate::ipc::IpcHandle;
use crate::theme::{apply_adm_theme, forest_dark_tokens, forest_light_tokens, parse_hex_color};
use crate::ui::shell::ShellRoot;

#[test]
fn theme_tokens_switch_between_forest_dark_light_high_contrast_and_accent() {
    apply_adm_theme(ThemeMode::Dark, VisualPreset::Modern, "");
    assert_eq!(current_theme_tokens(), forest_dark_tokens(None));

    apply_adm_theme(ThemeMode::Light, VisualPreset::Modern, "");
    assert_eq!(current_theme_tokens(), forest_light_tokens(None));

    apply_adm_theme(ThemeMode::Dark, VisualPreset::Modern, "#2563eb");
    assert_eq!(
        current_theme_tokens().accent_primary,
        parse_hex_color("#2563eb").unwrap()
    );

    apply_adm_theme(ThemeMode::Dark, VisualPreset::HighContrast, "");
    assert_eq!(current_theme_tokens().surface_canvas.r, 0);
}

#[test]
fn shell_switches_language_views_and_dismisses_banners_via_ui_test_harness() {
    apply_adm_theme(ThemeMode::Dark, VisualPreset::Modern, "");
    let mut state = DesktopState::default();
    state.ui.language = Language::ZhCn;
    state.ui.transient_notice = Some("已保存设置".into());
    state.update_status = UpdateCheckStatus::Available(UpdateInfo {
        current_version: "0.1.1".into(),
        latest_version: "0.2.0".into(),
        tag_name: "v0.2.0".into(),
        release_name: "ADM v0.2.0".into(),
        release_notes: "notes".into(),
        html_url: "https://example.com/v0.2.0".into(),
        published_at: None,
        asset_name: None,
        asset_download_url: None,
        asset_size: None,
    });
    let (ipc, _log) = IpcHandle::recorded();
    let ctx = AppCtx::for_test(state, ipc);

    let mut h = UiTestHarness::mount(ShellRoot::new(ctx.clone()), Size::new(1240.0, 760.0));
    let texts = h.rendered_texts();
    assert!(texts.iter().any(|t| t.contains("已保存设置")), "{texts:?}");
    assert!(texts.iter().any(|t| t.contains("v0.2.0")), "{texts:?}");

    // Switch language to English via reactive signal rebuild.
    ctx.update_state(|st| st.ui.language = Language::En);
    h.update();
    let en_texts = h.rendered_texts();
    assert!(
        en_texts.iter().any(|t| t.contains("Settings")),
        "{en_texts:?}"
    );

    // Switch views and verify Escape clears search query.
    h.runtime_mut().focus_next();
    ctx.update_state(|st| {
        st.ui.active_view = ActiveView::Tasks;
        st.search_query = "linux".into();
    });
    h.update();
    h.press_key(Key::Escape, Modifiers::default()).unwrap();
    assert!(ctx.state.get().search_query.is_empty());
}
