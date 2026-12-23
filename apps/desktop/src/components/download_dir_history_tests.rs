use dioxus::prelude::*;

use super::DownloadDirHistoryPicker;

#[component]
fn HistoryHarness(history: Vec<String>, initially_open: bool) -> Element {
    rsx! {
        DownloadDirHistoryPicker {
            history,
            on_pick: move |_| {},
            testid: "history".to_string(),
            initially_open,
        }
    }
}

#[test]
fn open_menu_lists_all_history_paths_without_prefix_filtering() {
    let html = dioxus_ssr::render_element(rsx! {
        HistoryHarness {
            history: vec![
                "D:\\Downloads".to_string(),
                "E:\\Media".to_string(),
                "F:\\Archive".to_string(),
            ],
            initially_open: true,
        }
    });

    assert!(html.contains(r#"aria-expanded="true""#));
    assert!(html.contains(r#"data-testid="history-menu""#));
    assert!(html.contains("overflow-y-auto"));
    for path in ["D:\\Downloads", "E:\\Media", "F:\\Archive"] {
        assert!(html.contains(path), "missing history path {path} in {html}");
    }
}

#[test]
fn closed_picker_does_not_render_the_menu() {
    let html = dioxus_ssr::render_element(rsx! {
        HistoryHarness { history: vec!["E:\\Media".to_string()], initially_open: false }
    });
    assert!(html.contains(r#"aria-expanded="false""#));
    assert!(html.contains(r#"data-testid="history""#));
    assert!(!html.contains(r#"data-testid="history-menu""#));
}

#[test]
fn open_menu_explains_when_history_is_empty() {
    let html = dioxus_ssr::render_element(rsx! {
        HistoryHarness { history: Vec::<String>::new(), initially_open: true }
    });
    assert!(html.contains("暂无历史下载路径"));
}
