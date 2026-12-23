use dioxus::prelude::*;

use crate::icons::IconClock;

#[component]
pub fn DownloadDirHistoryPicker(
    history: Vec<String>,
    on_pick: EventHandler<String>,
    testid: String,
    #[props(default)] initially_open: bool,
) -> Element {
    let mut open = use_signal(move || initially_open);
    let menu_testid = format!("{testid}-menu");

    rsx! {
        div { class: "relative shrink-0",
            button {
                class: "inline-flex h-7 w-7 items-center justify-center whitespace-nowrap rounded-md border border-border bg-card p-0 text-foreground transition-colors hover:bg-accent disabled:cursor-not-allowed disabled:opacity-50",
                r#type: "button",
                title: "历史下载路径",
                "aria-label": "历史下载路径",
                "aria-expanded": "{*open.read()}",
                "data-testid": "{testid}",
                onclick: move |_| {
                    let next = !*open.read();
                    open.set(next);
                },
                IconClock { size: 13 }
            }
            if *open.read() {
                div {
                    class: "absolute right-0 top-[calc(100%+4px)] z-[90] flex max-h-[240px] w-[340px] max-w-[70vw] flex-col gap-0.5 overflow-y-auto rounded-lg border border-border bg-popover p-1 shadow-xl",
                    "data-testid": "{menu_testid}",
                    if history.is_empty() {
                        div { class: "px-2.5 py-1.5 text-[11.5px] text-muted-foreground", "暂无历史下载路径" }
                    } else {
                        for item in history.iter() {
                            {
                                let value = item.clone();
                                let picker = on_pick;
                                let item_testid = format!("{testid}-{value}");
                                rsx! {
                                    button {
                                        key: "{item}",
                                        class: "w-full truncate rounded border-0 bg-transparent px-2 py-1.5 text-left text-xs text-popover-foreground hover:bg-accent",
                                        r#type: "button",
                                        title: "{item}",
                                        "data-testid": "{item_testid}",
                                        onclick: move |_| {
                                            picker.call(value.clone());
                                            open.set(false);
                                        },
                                        "{item}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "download_dir_history_tests.rs"]
mod tests;
