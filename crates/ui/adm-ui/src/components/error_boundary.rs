use dioxus::prelude::*;

/// Keep a rendering failure inside its own region so the rest of the app stays usable.
#[component]
pub fn UiErrorBoundary(
    #[props(default)] zh_cn: bool,
    #[props(default)] compact: bool,
    children: Element,
) -> Element {
    let title = if zh_cn {
        "此区域显示失败"
    } else {
        "This section failed to render"
    };
    let hint = if zh_cn {
        "仅此区域受影响，其他内容仍可正常使用。"
    } else {
        "Only this section is affected. The rest of the app is still usable."
    };
    let details_label = if zh_cn { "错误详情" } else { "Error details" };
    let retry = if zh_cn { "重试" } else { "Retry" };
    let container_class = if compact {
        "min-w-0 rounded-lg border border-status-danger/45 bg-card p-3 flex flex-col gap-2 text-xs"
    } else {
        "min-w-0 flex-1 overflow-auto m-3 rounded-lg border border-status-danger/45 bg-card p-4 flex flex-col gap-3 text-sm"
    };

    rsx! {
        ErrorBoundary {
            handle_error: move |errors: ErrorContext| {
                let details = errors
                    .error()
                    .map(|error| error.to_string())
                    .unwrap_or_default();
                let has_details = !details.is_empty();
                rsx! {
                    div {
                        class: container_class,
                        role: "alert",
                        "data-testid": "ui-error-boundary",
                        div { class: "flex items-center gap-2 font-semibold text-status-danger",
                            span { "⚠" }
                            span { "{title}" }
                        }
                        p { class: "m-0 text-terminal-muted", "{hint}" }
                        if has_details {
                            details { class: "text-[11px] text-terminal-muted",
                                summary { "{details_label}" }
                                pre { class: "mt-1 whitespace-pre-wrap break-all font-mono", "{details}" }
                            }
                        }
                        div { class: "flex justify-start",
                            button {
                                r#type: "button",
                                class: "inline-flex items-center justify-center h-7 px-3 rounded-md border border-border bg-card text-foreground text-xs font-medium cursor-pointer hover:bg-accent",
                                "data-testid": "btn-ui-error-retry",
                                onclick: move |_| errors.clear_errors(),
                                "{retry}"
                            }
                        }
                    }
                }
            },
            {children}
        }
    }
}

#[cfg(test)]
#[path = "error_boundary_tests.rs"]
mod tests;
