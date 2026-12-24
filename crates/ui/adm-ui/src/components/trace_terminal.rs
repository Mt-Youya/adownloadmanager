//! Live Probe command bar and `$` Daemon Trace terminal card matching the official website UI.

use adm_ipc::{is_active_task_status, TaskStatusDto};
use dioxus::prelude::*;

use crate::segments::derive_terminal_lines;

#[component]
pub fn ProbeCommandBar(task: TaskStatusDto) -> Element {
    let active = is_active_task_status(&task.status);
    let summary = task
        .probe_summary
        .clone()
        .unwrap_or_else(|| format!("{} ({})", task.status, task.filename));

    rsx! {
        div {
            class: "flex shrink-0 items-start gap-[7px] px-3 py-2 rounded-md border border-terminal-border bg-foreground/5 font-mono text-[12px] text-terminal-foreground",
            "data-testid": "wb-probe-bar",
            span { class: "shrink-0 text-primary font-semibold select-none", "$" }
            span { class: "min-w-0 wrap-break-word", "adm probe -> {summary}" }
            if active {
                span {
                    class: "shrink-0 mt-[2px] inline-block w-[6px] h-[14px] bg-primary animate-[adm-wb-caret_1.1s_steps(1)_infinite] motion-reduce:animate-none in-data-[reduced-motion=true]:animate-none",
                    "aria-hidden": "true",
                }
            }
        }
    }
}

#[component]
pub fn TraceTerminalCard(task: TaskStatusDto, #[props(default)] zh_cn: bool) -> Element {
    let lines = derive_terminal_lines(&task, zh_cn);
    let count = lines.len();

    rsx! {
        div {
            class: "flex shrink-0 flex-col gap-[6px] px-[14px] py-[13px] rounded-lg border border-terminal-border bg-[color-mix(in_oklch,var(--background)_82%,var(--terminal))] font-mono text-[12px] leading-[1.55] text-terminal-foreground min-h-[112px]",
            "data-testid": "wb-trace-terminal",
            "aria-label": "adm-daemon live trace",
            div { class: "flex items-center justify-between gap-3 pb-1 mb-1 border-b border-terminal-border/70 text-[11px] text-terminal-muted",
                span { class: "font-semibold tracking-wide", if zh_cn { "运行日志" } else { "Activity log" } }
                span { class: "tabular-nums",
                    if zh_cn { "共 {count} 条 · 全部显示" } else { "{count} entries · all shown" }
                }
            }
            for (idx, line) in lines.into_iter().enumerate() {
                span { key: "trace-{idx}", class: "flex gap-2 items-baseline",
                    span { class: "text-status-success text-[10px] select-none shrink-0", "●" }
                    span { class: "min-w-0 wrap-break-word", "{line}" }
                }
            }
        }
    }
}
