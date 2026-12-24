use dioxus::prelude::*;

#[component]
pub fn DownloadDirHistoryPicker(
    history: Vec<String>,
    on_pick: EventHandler<String>,
    testid: String,
) -> Element {
    let mut selected = use_signal(String::new);
    let empty = history.is_empty();

    rsx! {
        select {
            class: "h-7 w-8 shrink-0 cursor-pointer rounded-md border border-border bg-card px-1 text-xs text-foreground transition-colors hover:bg-accent disabled:cursor-not-allowed disabled:opacity-50",
            title: "历史下载路径",
            "aria-label": "历史下载路径",
            "data-testid": "{testid}",
            disabled: empty,
            value: "{selected.read()}",
            onchange: move |evt| {
                let picked = evt.value();
                if picked.is_empty() {
                    return;
                }
                on_pick.call(picked);
                selected.set(String::new());
            },
            option {
                value: "",
                selected: true,
                if empty { "暂无历史下载路径" } else { "历史路径" }
            }
            for item in history.iter() {
                option { value: "{item}", "{item}" }
            }
        }
    }
}

#[cfg(test)]
#[path = "download_dir_history_tests.rs"]
mod tests;
