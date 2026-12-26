use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use async_channel::Receiver;
use contracts::{Bus, PATH_MODE_CREATE, PATH_MODE_OPEN};
use gpui::{
    App, Bounds, Context, Div, FocusHandle, KeyDownEvent, MouseButton, PathPromptOptions,
    SharedString, Window, WindowBounds, WindowOptions, deferred, div, prelude::*, px, rgb, size,
};
use gpui_component::Root;
use gpui_platform::application;
use ui_api::{
    BuiltView, ItemDescriptor, ItemKind, LayoutState, MenuDescriptor, MenuEntryDescriptor, Region,
    Registry, ViewContainer,
};

use super::contract::Command;
use super::events::{dispatch_command, publish_path_result};
use super::service::WindowService;

/// Root GPUI view rendering the 7-region IDE workspace from `Registry` and `LayoutState`.
pub struct Workspace {
    focus_handle: FocusHandle,
    registry: Registry,
    layout: LayoutState,
    service: Arc<Mutex<WindowService>>,
    bus: Arc<dyn Bus>,
    open_menu: Option<String>,
    view_cache: HashMap<String, BuiltView>,
}

impl Workspace {
    pub fn new(
        registry: Registry,
        layout: LayoutState,
        service: Arc<Mutex<WindowService>>,
        bus: Arc<dyn Bus>,
        refresh_rx: Receiver<()>,
        path_req_rx: Receiver<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle, cx);
        spawn_refresh_loop(refresh_rx, cx);
        spawn_path_picker_loop(path_req_rx, bus.clone(), cx);

        Self {
            focus_handle,
            registry,
            layout,
            service,
            bus,
            open_menu: None,
            view_cache: HashMap::new(),
        }
    }

    fn lines(&self) -> Vec<String> {
        match self.service.lock() {
            Ok(guard) => guard.lines().to_vec(),
            Err(_) => Vec::new(),
        }
    }

    fn close_menu(&mut self, cx: &mut Context<Self>) {
        if self.open_menu.take().is_some() {
            cx.notify();
        }
    }

    fn toggle_menu(&mut self, menu_id: String, cx: &mut Context<Self>) {
        if self.open_menu.as_deref() == Some(menu_id.as_str()) {
            self.open_menu = None;
        } else {
            self.open_menu = Some(menu_id);
        }
        cx.notify();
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
                        this.close_menu(cx);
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

    fn render_menu_entry(
        &self,
        entry: &MenuEntryDescriptor,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let action = entry.action_id.clone();
        let id = SharedString::from(entry.id.clone());
        let label = entry.label.clone();
        div()
            .id(id)
            .px_3()
            .py_1()
            .rounded_sm()
            .hover(|s| s.bg(rgb(0x45475a)))
            .cursor_pointer()
            .text_sm()
            .text_color(rgb(0xcdd6f4))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |this, _, _, cx| {
                this.open_menu = None;
                dispatch_command(
                    &this.service,
                    &*this.bus,
                    Command::ClickButton {
                        button_id: action.clone(),
                    },
                );
                cx.notify();
            }))
            .child(label)
    }

    fn render_menu(&self, menu: &MenuDescriptor, cx: &mut Context<Self>) -> Div {
        let menu_id = menu.id.clone();
        let is_open = self.open_menu.as_deref() == Some(menu.id.as_str());
        let id = SharedString::from(format!("menu-{}", menu.id));
        let label = menu.label.clone();

        let btn = div()
            .id(id)
            .px_2()
            .py_0p5()
            .rounded_sm()
            .bg(if is_open { rgb(0x45475a) } else { rgb(0x181825) })
            .hover(|s| s.bg(rgb(0x313244)))
            .cursor_pointer()
            .text_sm()
            .text_color(rgb(0xcdd6f4))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |this, _, _, cx| {
                this.toggle_menu(menu_id.clone(), cx);
            }))
            .child(label);

        let mut wrapper = div().relative().child(btn);
        if is_open {
            let entries = self.registry.menu_entries(&menu.id);
            let mut dropdown = div()
                .absolute()
                .top_full()
                .left_0()
                .min_w(px(160.0))
                .p_1()
                .rounded_md()
                .bg(rgb(0x1e1e2e))
                .border_1()
                .border_color(rgb(0x45475a))
                .shadow_md()
                .flex()
                .flex_col()
                .gap_0p5()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());

            for entry in entries {
                dropdown = dropdown.child(self.render_menu_entry(entry, cx));
            }
            wrapper = wrapper.child(deferred(dropdown).with_priority(1));
        }
        wrapper
    }

    fn ensure_container_views_built(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let regions = [
            Region::ActivityBar,
            Region::PrimarySideBar,
            Region::SecondarySideBar,
            Region::Panel,
        ];
        for region in regions {
            let container_ids: Vec<String> = self
                .registry
                .containers(region)
                .into_iter()
                .map(|c| c.id.clone())
                .collect();
            for cid in container_ids {
                let views: Vec<_> = self
                    .registry
                    .views(&cid)
                    .into_iter()
                    .map(|v| (v.id.clone(), v.build.clone()))
                    .collect();
                for (vid, build) in views {
                    if !self.view_cache.contains_key(&vid) {
                        let built = build(window, cx);
                        (built.set_active)(true, cx);
                        self.view_cache.insert(vid, built);
                    }
                }
            }
        }
    }

    fn render_container(&self, container: &ViewContainer) -> Div {
        let views = self.registry.views(&container.id);
        let mut box_el = div().flex().flex_col().gap_1().flex_1().w_full().child(
            div()
                .text_xs()
                .text_color(rgb(0x7f849c))
                .child(container.title.clone()),
        );

        for view in views {
            if let Some(built) = self.view_cache.get(&view.id) {
                box_el = box_el.child(div().flex_1().w_full().child(built.view.clone()));
            } else {
                box_el = box_el.child(
                    div()
                        .text_xs()
                        .text_color(rgb(0x9399b2))
                        .child(view.title.clone()),
                );
            }
        }
        box_el
    }

    fn render_region_body(&self, region: Region, horizontal: bool, cx: &mut Context<Self>) -> Div {
        let items = self.registry.items_in_region(region);
        let menus = self.registry.menus_in_region(region);
        let containers = self.registry.containers(region);
        let lines = if region == Region::EditorArea {
            self.lines()
        } else {
            Vec::new()
        };

        let mut body = if horizontal {
            div().flex().flex_row().items_center().gap_2().size_full().px_2()
        } else {
            div().flex().flex_col().gap_2().size_full().p_2()
        };

        if items.is_empty() && menus.is_empty() && containers.is_empty() && lines.is_empty() {
            return body.child(
                div()
                    .text_xs()
                    .text_color(rgb(0x6c7086))
                    .child(region.title()),
            );
        }

        for menu in menus {
            body = body.child(self.render_menu(menu, cx));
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
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.ensure_container_views_built(window, cx);
        let sizes = &self.layout.region_sizes;
        let border = rgb(0x313244);

        let title_bar = div()
            .h(px(sizes.title_bar_height as f32))
            .w_full()
            .bg(rgb(0x181825))
            .border_b_1()
            .border_color(border)
            .child(self.render_region_body(Region::TitleBar, true, cx));

        let activity_bar = div()
            .w(px(sizes.activity_bar_width as f32))
            .h_full()
            .bg(rgb(0x181825))
            .border_r_1()
            .border_color(border)
            .child(self.render_region_body(Region::ActivityBar, false, cx));

        let primary_sidebar = div()
            .w(px(sizes.primary_sidebar_width as f32))
            .h_full()
            .bg(rgb(0x1e1e2e))
            .border_r_1()
            .border_color(border)
            .child(self.render_region_body(Region::PrimarySideBar, false, cx));

        let editor_area = div()
            .flex_1()
            .w_full()
            .bg(rgb(0x1e1e2e))
            .child(self.render_region_body(Region::EditorArea, false, cx));

        let panel = div()
            .h(px(sizes.panel_height as f32))
            .w_full()
            .bg(rgb(0x181825))
            .border_t_1()
            .border_color(border)
            .child(self.render_region_body(Region::Panel, false, cx));

        let secondary_sidebar = div()
            .w(px(sizes.secondary_sidebar_width as f32))
            .h_full()
            .bg(rgb(0x1e1e2e))
            .border_l_1()
            .border_color(border)
            .child(self.render_region_body(Region::SecondarySideBar, false, cx));

        let status_bar = div()
            .h(px(sizes.status_bar_height as f32))
            .w_full()
            .bg(rgb(0x181825))
            .border_t_1()
            .border_color(border)
            .child(self.render_region_body(Region::StatusBar, true, cx));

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
            .id("workspace-root")
            .track_focus(&self.focus_handle)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.close_menu(cx)),
            )
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" {
                    this.close_menu(cx);
                }
            }))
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

fn spawn_refresh_loop(refresh_rx: Receiver<()>, cx: &mut Context<Workspace>) {
    cx.spawn(async move |this, cx| {
        while refresh_rx.recv().await.is_ok() {
            if this.update(cx, |_, cx| cx.notify()).is_err() {
                break;
            }
        }
    })
    .detach();
}

fn spawn_path_picker_loop(
    path_req_rx: Receiver<String>,
    bus: Arc<dyn Bus>,
    cx: &mut Context<Workspace>,
) {
    cx.spawn(async move |_, cx| {
        while let Ok(mode) = path_req_rx.recv().await {
            let picked = prompt_path_for_mode(&mode, cx).await;
            publish_path_result(&*bus, picked);
        }
    })
    .detach();
}

async fn prompt_path_for_mode(mode: &str, cx: &mut gpui::AsyncApp) -> Option<PathBuf> {
    if mode == PATH_MODE_OPEN {
        let rx = cx.update(|cx| {
            cx.prompt_for_paths(PathPromptOptions {
                files: false,
                directories: true,
                multiple: false,
                prompt: None,
            })
        });
        return rx.await.ok()?.ok()??.into_iter().next();
    }

    if mode == PATH_MODE_CREATE {
        let base = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let rx = cx.update(|cx| cx.prompt_for_new_path(&base, Some("new_project")));
        return rx.await.ok()?.ok()?;
    }

    None
}

/// Opens the GPUI workspace window and runs the event loop on the main thread.
pub fn run_window(
    registry: Registry,
    layout: LayoutState,
    service: Arc<Mutex<WindowService>>,
    bus: Arc<dyn Bus>,
    refresh_rx: Receiver<()>,
    path_req_rx: Receiver<String>,
) {
    application()
        .with_assets(gpui_kit_assets::Assets)
        .run(move |cx: &mut App| {
            gpui_component::init(cx);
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
                move |window, cx| {
                    let workspace = cx.new(|cx| {
                        Workspace::new(
                            registry,
                            layout,
                            service,
                            bus,
                            refresh_rx,
                            path_req_rx,
                            window,
                            cx,
                        )
                    });
                    cx.new(|cx| Root::new(workspace, window, cx))
                },
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
