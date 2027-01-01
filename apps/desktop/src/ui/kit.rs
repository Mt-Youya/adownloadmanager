//! Reusable styled layout primitives shared across all ADM Ironside domain views and dialogs.

use ironside_core::component::{OverlaySpec, WidgetNode};
use ironside_core::geometry::Insets;
use ironside_core::style::{
    Border, BorderStyle, Color, FlexAlign, FlexDirection, FlexLayout, LayoutMode, Overflow, Style,
};
use ironside_widget::{Button, current_theme_tokens};

pub fn hstack(children: Vec<WidgetNode>, gap: f32, main_align: FlexAlign) -> WidgetNode {
    WidgetNode::container(children).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Row,
            main_align,
            cross_align: FlexAlign::Center,
            gap,
        })),
        ..Style::default()
    })
}

pub fn vstack(children: Vec<WidgetNode>, gap: f32) -> WidgetNode {
    WidgetNode::container(children).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            main_align: FlexAlign::Start,
            cross_align: FlexAlign::Stretch,
            gap,
        })),
        ..Style::default()
    })
}

pub fn scroll_vstack(children: Vec<WidgetNode>, gap: f32, max_height: Option<f32>) -> WidgetNode {
    WidgetNode::container(children).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            main_align: FlexAlign::Start,
            cross_align: FlexAlign::Stretch,
            gap,
        })),
        overflow: Some(Overflow::Auto),
        flex_grow: Some(1.0),
        max_height,
        ..Style::default()
    })
}

pub fn card(children: Vec<WidgetNode>, gap: f32) -> WidgetNode {
    let tokens = current_theme_tokens();
    WidgetNode::container(children).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            main_align: FlexAlign::Start,
            cross_align: FlexAlign::Stretch,
            gap,
        })),
        padding: Some(Insets::all(12.0)),
        background_color: Some(tokens.surface_panel),
        corner_radius: Some(8.0),
        border: Some(Border {
            width: 1.0,
            color: tokens.border_normal,
            style: BorderStyle::Solid,
        }),
        ..Style::default()
    })
}

pub fn title_text(text: impl Into<String>, size: f32) -> WidgetNode {
    let tokens = current_theme_tokens();
    WidgetNode::text(text).with_style(Style {
        color: Some(tokens.text_title),
        font_size: Some(size),
        ..Style::empty()
    })
}

pub fn body_text(text: impl Into<String>) -> WidgetNode {
    let tokens = current_theme_tokens();
    WidgetNode::text(text).with_style(Style {
        color: Some(tokens.text_primary),
        font_size: Some(13.0),
        ..Style::empty()
    })
}

pub fn muted_text(text: impl Into<String>) -> WidgetNode {
    let tokens = current_theme_tokens();
    WidgetNode::text(text).with_style(Style {
        color: Some(tokens.text_muted),
        font_size: Some(12.0),
        ..Style::empty()
    })
}

pub fn badge(text: impl Into<String>, fg: Color, bg: Color) -> WidgetNode {
    WidgetNode::container(vec![WidgetNode::text(text).with_style(Style {
        color: Some(fg),
        font_size: Some(11.0),
        ..Style::empty()
    })])
    .with_style(Style {
        padding: Some(Insets::new(2.0, 8.0, 2.0, 8.0)),
        background_color: Some(bg),
        corner_radius: Some(999.0),
        ..Style::default()
    })
}

pub fn status_badge(text: impl Into<String>, color: Color) -> WidgetNode {
    let tokens = current_theme_tokens();
    badge(text, color, tokens.surface_control)
}

pub fn divider() -> WidgetNode {
    let tokens = current_theme_tokens();
    WidgetNode::container(Vec::new()).with_style(Style {
        height: Some(1.0),
        background_color: Some(tokens.border_normal),
        ..Style::default()
    })
}

pub fn field_row(label: impl Into<String>, control: WidgetNode) -> WidgetNode {
    vstack(vec![muted_text(label), control], 4.0)
}

pub fn primary_button(label: impl Into<String>, on_click: impl Fn() + 'static) -> WidgetNode {
    let tokens = current_theme_tokens();
    WidgetNode::component(Button::new(label).on_click(on_click)).with_style(Style {
        background_color: Some(tokens.accent_primary),
        color: Some(tokens.text_on_accent),
        corner_radius: Some(6.0),
        ..Style::default()
    })
}

pub fn subtle_button(label: impl Into<String>, on_click: impl Fn() + 'static) -> WidgetNode {
    WidgetNode::component(Button::new(label).on_click(on_click))
}

pub fn danger_button(label: impl Into<String>, on_click: impl Fn() + 'static) -> WidgetNode {
    let tokens = current_theme_tokens();
    WidgetNode::component(Button::new(label).on_click(on_click)).with_style(Style {
        background_color: Some(tokens.status_danger),
        color: Some(Color::rgb(255, 255, 255)),
        corner_radius: Some(6.0),
        ..Style::default()
    })
}

pub fn nav_item(
    label: impl Into<String>,
    active: bool,
    on_click: impl Fn() + 'static,
) -> WidgetNode {
    let tokens = current_theme_tokens();
    let style = if active {
        Style {
            background_color: Some(tokens.surface_control),
            border: Some(Border {
                width: 1.0,
                color: tokens.accent_primary,
                style: BorderStyle::Solid,
            }),
            corner_radius: Some(6.0),
            ..Style::default()
        }
    } else {
        Style {
            corner_radius: Some(6.0),
            ..Style::default()
        }
    };
    WidgetNode::component(Button::new(label).on_click(on_click)).with_style(style)
}

/// Wraps modal panel children inside Ironside's modal overlay stack with Forest & Pale-Lime chrome.
pub fn modal_overlay(title: impl Into<String>, width: f32, body: Vec<WidgetNode>) -> WidgetNode {
    let tokens = current_theme_tokens();
    let mut children = Vec::with_capacity(body.len() + 2);
    children.push(title_text(title, 15.5));
    children.push(divider());
    children.extend(body);

    let panel = WidgetNode::container(children).with_style(Style {
        layout: Some(LayoutMode::Flex(FlexLayout {
            direction: FlexDirection::Column,
            main_align: FlexAlign::Start,
            cross_align: FlexAlign::Stretch,
            gap: 10.0,
        })),
        width: Some(width),
        padding: Some(Insets::all(18.0)),
        background_color: Some(tokens.surface_popup),
        corner_radius: Some(10.0),
        border: Some(Border {
            width: 1.0,
            color: tokens.border_normal,
            style: BorderStyle::Solid,
        }),
        ..Style::default()
    });
    WidgetNode::container(vec![WidgetNode::overlay(OverlaySpec::modal(), panel)])
}

/// Test helper locating the layout center of a visible widget whose text contains `needle` and
/// dispatching a left click via `UiTestHarness::click_at`.
#[cfg(test)]
pub(crate) fn click_text(h: &mut ironside_widget::UiTestHarness, needle: &str) {
    use ironside_core::geometry::Point;
    use ironside_core::widget::WidgetKind;

    let tree = h.runtime().widget_tree().expect("mounted widget tree");
    let mut stack = vec![tree.root().id()];
    let mut exact = None;
    let mut partial = None;
    while let Some(id) = stack.pop() {
        let Some(widget) = tree.get(id) else { continue };
        let (is_exact, is_partial) = match widget.kind() {
            WidgetKind::Text(t) => (t == needle, t.contains(needle)),
            WidgetKind::RichText(spans) => (
                spans.iter().any(|s| s.text == needle),
                spans.iter().any(|s| s.text.contains(needle)),
            ),
            _ => (false, false),
        };
        if (is_exact || is_partial)
            && let Some(geom) = h.layout().geometry(id)
        {
            let r = geom.rect;
            let pt = Point::new(r.x + r.width * 0.5, r.y + r.height * 0.5);
            if is_exact {
                exact = Some(pt);
                break;
            } else if partial.is_none() {
                partial = Some(pt);
            }
        }
        stack.extend(widget.children().iter().rev().copied());
    }
    let pt = exact.or(partial).unwrap_or_else(|| {
        panic!(
            "no rendered widget text contains {needle:?}; texts={:?}",
            h.rendered_texts()
        )
    });
    h.click_at(pt).expect("click_at succeeded");
}
