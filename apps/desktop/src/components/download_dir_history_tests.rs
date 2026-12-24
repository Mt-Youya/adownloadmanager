use dioxus::prelude::*;

use super::DownloadDirHistoryPicker;

#[component]
fn HistoryHarness(history: Vec<String>) -> Element {
    rsx! {
        DownloadDirHistoryPicker {
            history,
            on_pick: move |_| {},
            testid: "history".to_string(),
        }
    }
}

#[test]
fn picker_renders_native_select_with_all_history_paths() {
    let html = dioxus_ssr::render_element(rsx! {
        HistoryHarness {
            history: vec![
                "D:\\Downloads".to_string(),
                "E:\\Media".to_string(),
                "F:\\Archive".to_string(),
            ],
        }
    });

    assert!(html.contains("<select"));
    assert!(html.contains(r#"aria-label="历史下载路径""#));
    assert!(html.contains(r#"data-testid="history""#));
    assert!(!html.contains("datalist"));
    for path in ["D:\\Downloads", "E:\\Media", "F:\\Archive"] {
        assert!(html.contains(path), "missing history path {path} in {html}");
    }
}

#[test]
fn empty_history_disables_the_select_but_explains_why() {
    let html = dioxus_ssr::render_element(rsx! {
        HistoryHarness { history: Vec::<String>::new() }
    });
    assert!(html.contains("disabled"));
    assert!(html.contains("暂无历史下载路径"));
}
