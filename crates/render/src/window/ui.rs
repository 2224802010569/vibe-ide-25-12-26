use std::sync::{Arc, Mutex};

use gpui::{
    App, Bounds, Context, Div, SharedString, Window, WindowBounds, WindowOptions, div, prelude::*,
    px, rgb, size,
};
use gpui_platform::application;

use crate::bus::Bus;
use crate::layout::LayoutState;
use crate::registry::{ItemDescriptor, ItemKind, Region, Registry, ViewContainer};

use super::contract::Command;
use super::events::dispatch_command;
use super::service::WindowService;

/// Root GPUI view rendering the 7-region IDE workspace from `Registry` and `LayoutState`.
pub struct Workspace {
    registry: Registry,
    layout: LayoutState,
    service: Arc<Mutex<WindowService>>,
    bus: Arc<dyn Bus>,
}

impl Workspace {
    pub fn new(
        registry: Registry,
        layout: LayoutState,
        service: Arc<Mutex<WindowService>>,
        bus: Arc<dyn Bus>,
    ) -> Self {
        Self {
            registry,
            layout,
            service,
            bus,
        }
    }

    fn lines(&self) -> Vec<String> {
        match self.service.lock() {
            Ok(guard) => guard.lines().to_vec(),
            Err(_) => Vec::new(),
        }
    }

    fn render_item(&self, item: &ItemDescriptor, cx: &mut Context<Self>) -> gpui::AnyElement {
        match &item.kind {
            ItemKind::Button { action_id, label } => {
                let action = action_id.clone();
                let id = SharedString::from(item.id.clone());
                let text = label.clone();
                div()
                    .id(id)
                    .px_3()
                    .py_1()
                    .rounded_md()
                    .bg(rgb(0x313244))
                    .hover(|s| s.bg(rgb(0x45475a)))
                    .cursor_pointer()
                    .text_sm()
                    .text_color(rgb(0xcdd6f4))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        dispatch_command(
                            &this.service,
                            &*this.bus,
                            Command::ClickButton {
                                button_id: action.clone(),
                            },
                        );
                        cx.notify();
                    }))
                    .child(text)
                    .into_any_element()
            }
            ItemKind::Label { text } => div()
                .text_sm()
                .text_color(rgb(0xa6adc8))
                .child(text.clone())
                .into_any_element(),
        }
    }

    fn render_container(&self, container: &ViewContainer) -> Div {
        let views = self.registry.views(&container.id);
        let mut box_el = div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(0x7f849c))
                    .child(container.title.clone()),
            );

        for view in views {
            box_el = box_el.child(
                div()
                    .text_xs()
                    .text_color(rgb(0x9399b2))
                    .child(view.title.clone()),
            );
        }
        box_el
    }

    fn render_region_body(&self, region: Region, cx: &mut Context<Self>) -> Div {
        let items = self.registry.items_in_region(region);
        let containers = self.registry.containers(region);
        let lines = if region == Region::EditorArea {
            self.lines()
        } else {
            Vec::new()
        };

        let mut body = div().flex().flex_col().gap_2().size_full().p_2();
        if items.is_empty() && containers.is_empty() && lines.is_empty() {
            return body.child(
                div()
                    .text_xs()
                    .text_color(rgb(0x6c7086))
                    .child(region.title()),
            );
        }

        for item in items {
            body = body.child(self.render_item(item, cx));
        }
        for container in containers {
            body = body.child(self.render_container(container));
        }
        for line in lines {
            body = body.child(div().text_sm().text_color(rgb(0xcdd6f4)).child(line));
        }
        body
    }
}

impl Render for Workspace {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes = &self.layout.region_sizes;
        let border = rgb(0x313244);

        let title_bar = div()
            .h(px(sizes.title_bar_height as f32))
            .w_full()
            .bg(rgb(0x181825))
            .border_b_1()
            .border_color(border)
            .child(self.render_region_body(Region::TitleBar, cx));

        let activity_bar = div()
            .w(px(sizes.activity_bar_width as f32))
            .h_full()
            .bg(rgb(0x181825))
            .border_r_1()
            .border_color(border)
            .child(self.render_region_body(Region::ActivityBar, cx));

        let primary_sidebar = div()
            .w(px(sizes.primary_sidebar_width as f32))
            .h_full()
            .bg(rgb(0x1e1e2e))
            .border_r_1()
            .border_color(border)
            .child(self.render_region_body(Region::PrimarySideBar, cx));

        let editor_area = div()
            .flex_1()
            .w_full()
            .bg(rgb(0x1e1e2e))
            .child(self.render_region_body(Region::EditorArea, cx));

        let panel = div()
            .h(px(sizes.panel_height as f32))
            .w_full()
            .bg(rgb(0x181825))
            .border_t_1()
            .border_color(border)
            .child(self.render_region_body(Region::Panel, cx));

        let secondary_sidebar = div()
            .w(px(sizes.secondary_sidebar_width as f32))
            .h_full()
            .bg(rgb(0x1e1e2e))
            .border_l_1()
            .border_color(border)
            .child(self.render_region_body(Region::SecondarySideBar, cx));

        let status_bar = div()
            .h(px(sizes.status_bar_height as f32))
            .w_full()
            .bg(rgb(0x181825))
            .border_t_1()
            .border_color(border)
            .child(self.render_region_body(Region::StatusBar, cx));

        let center = div().flex_1().h_full().flex().flex_col().child(editor_area).child(panel);
        let middle = div()
            .flex_1()
            .w_full()
            .flex()
            .flex_row()
            .child(activity_bar)
            .child(primary_sidebar)
            .child(center)
            .child(secondary_sidebar);

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0x1e1e2e))
            .text_color(rgb(0xcdd6f4))
            .child(title_bar)
            .child(middle)
            .child(status_bar)
    }
}

/// Opens the GPUI workspace window and runs the event loop on the main thread.
pub fn run_window(
    registry: Registry,
    layout: LayoutState,
    service: Arc<Mutex<WindowService>>,
    bus: Arc<dyn Bus>,
) {
    application().run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1100.0), px(720.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some("vibe-ide".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            move |_window, cx| {
                cx.new(|_cx| Workspace::new(registry, layout, service, bus))
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
