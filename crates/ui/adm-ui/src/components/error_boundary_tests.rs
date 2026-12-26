use super::*;

#[component]
fn BrokenSection() -> Element {
    panic!("simulated section render failure");
}

#[component]
fn BoundaryHarness() -> Element {
    rsx! {
        div {
            UiErrorBoundary { zh_cn: true, compact: true, BrokenSection {} }
            p { "data-testid": "healthy-sibling", "still works" }
        }
    }
}

#[test]
fn error_boundary_contains_panics_to_one_region() {
    let mut dom = VirtualDom::new(BoundaryHarness);
    dom.rebuild(&mut dioxus_core::NoOpMutations);
    dom.render_immediate(&mut dioxus_core::NoOpMutations);
    dom.render_immediate(&mut dioxus_core::NoOpMutations);
    let html = dioxus_ssr::render(&dom);

    assert!(html.contains("此区域显示失败"));
    assert!(html.contains("仅此区域受影响"));
    assert!(html.contains("重试"));
    assert!(html.contains("still works"));
}
