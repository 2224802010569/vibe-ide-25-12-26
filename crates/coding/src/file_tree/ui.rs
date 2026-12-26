use std::path::PathBuf;
use std::sync::Arc;

use async_channel::Receiver;
use contracts::{
    ACTION_CODING_FILE_TREE_FILE_SELECTED, ACTION_CODING_PROJECT_OPEN,
    ACTION_RENDER_BUTTON_CLICKED, Bus, Envelope,
};
use gpui::{
    Context, Entity, Focusable as _, KeyDownEvent, SharedString, Subscription, Window, div,
    prelude::*, px, rgb,
};
use gpui_component::button::{Button, ButtonVariants};
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::menu::ContextMenuExt;
use gpui_component::{IconName, Sizable, WindowExt};

use super::service::{FileTreeService, TreeRow};

pub const UC_ID: &str = "coding.file_tree";
pub const SOURCE: &str = "coding";

#[derive(Debug, Clone, PartialEq, Eq)]
enum InlineEditKind {
    NewFile,
    NewFolder,
    Rename(PathBuf),
}

struct InlineEdit {
    kind: InlineEditKind,
    state: Entity<InputState>,
    _sub: Subscription,
}

/// GPUI view for `coding/file_tree` rendered inside PrimarySideBar's Explorer container.
pub struct FileTreeView {
    service: FileTreeService,
    bus: Arc<dyn Bus>,
    inline_edit: Option<InlineEdit>,
    error_msg: Option<String>,
    active: bool,
    next_id: u64,
}

impl FileTreeView {
    pub fn new(
        bus: Arc<dyn Bus>,
        root_rx: Receiver<PathBuf>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.spawn(async move |this, cx| {
            while let Ok(root) = root_rx.recv().await {
                if this
                    .update(cx, |view, cx| {
                        view.on_project_opened(root, cx);
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();

        Self {
            service: FileTreeService::new(),
            bus,
            inline_edit: None,
            error_msg: None,
            active: true,
            next_id: 1,
        }
    }

    pub fn set_active(&mut self, active: bool) {
        self.active = active;
    }

    fn on_project_opened(&mut self, root: PathBuf, cx: &mut Context<Self>) {
        self.inline_edit = None;
        self.error_msg = self.service.set_root(root).err();
        cx.notify();
    }

    fn publish(&mut self, action: &str, payload: String) {
        let id = self.next_id;
        self.next_id += 1;
        self.bus.publish(Envelope {
            id,
            uc_id: UC_ID.to_string(),
            source: SOURCE.to_string(),
            action: action.to_string(),
            payload,
        });
    }

    fn start_inline_edit(
        &mut self,
        kind: InlineEditKind,
        initial: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let state = cx.new(|cx| InputState::new(window, cx).default_value(initial));
        let focus = state.read(cx).focus_handle(cx);
        window.focus(&focus, cx);

        let sub = cx.subscribe_in(
            &state,
            window,
            |this, _state, event: &InputEvent, _window, cx| match event {
                InputEvent::PressEnter { .. } | InputEvent::Blur => {
                    this.commit_inline_edit(cx);
                }
                _ => {}
            },
        );

        self.inline_edit = Some(InlineEdit {
            kind,
            state,
            _sub: sub,
        });
        self.error_msg = None;
        cx.notify();
    }

    fn cancel_inline_edit(&mut self, cx: &mut Context<Self>) {
        if self.inline_edit.take().is_some() {
            cx.notify();
        }
    }

    fn commit_inline_edit(&mut self, cx: &mut Context<Self>) {
        let Some(edit) = self.inline_edit.take() else {
            return;
        };
        let name = edit.state.read(cx).value().trim().to_string();
        if name.is_empty() {
            cx.notify();
            return;
        }

        let res = match edit.kind {
            InlineEditKind::NewFile => self.service.create_file(&name).map(|_| ()),
            InlineEditKind::NewFolder => self.service.create_folder(&name).map(|_| ()),
            InlineEditKind::Rename(target) => self.service.rename(&target, &name).map(|_| ()),
        };
        self.error_msg = res.err();
        cx.notify();
    }

    fn confirm_delete(&mut self, target: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        let name = target
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| target.display().to_string());
        let is_dir = target.is_dir();
        let detail = if is_dir {
            format!(
                "Delete folder \"{name}\" and all of its contents? This action cannot be undone."
            )
        } else {
            format!("Delete file \"{name}\"? This action cannot be undone.")
        };

        let view_entity = cx.entity().clone();
        window.open_alert_dialog(cx, move |dialog, _, _| {
            let target_for_ok = target.clone();
            let view_for_ok = view_entity.clone();
            dialog
                .confirm()
                .title("Confirm Delete")
                .child(div().text_sm().child(detail.clone()))
                .on_ok(move |_, _, cx| {
                    view_for_ok.update(cx, |this, cx| {
                        this.error_msg = this.service.delete(&target_for_ok).err();
                        cx.notify();
                    });
                    true
                })
        });
    }

    fn render_header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let root_name = self.service.root_name().unwrap_or_default();
        div()
            .w_full()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .px_1()
            .py_1()
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(0xcdd6f4))
                    .truncate()
                    .child(root_name),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_0p5()
                    .child(
                        Button::new("ft-new-file")
                            .ghost()
                            .xsmall()
                            .icon(IconName::Plus)
                            .tooltip("New File")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.start_inline_edit(InlineEditKind::NewFile, "", window, cx);
                            })),
                    )
                    .child(
                        Button::new("ft-new-folder")
                            .ghost()
                            .xsmall()
                            .icon(IconName::Folder)
                            .tooltip("New Folder")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.start_inline_edit(InlineEditKind::NewFolder, "", window, cx);
                            })),
                    )
                    .child(
                        Button::new("ft-refresh")
                            .ghost()
                            .xsmall()
                            .icon(IconName::RefreshCw)
                            .tooltip("Refresh")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.error_msg = this.service.refresh().err();
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("ft-collapse-all")
                            .ghost()
                            .xsmall()
                            .icon(IconName::Minus)
                            .tooltip("Collapse All")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.service.collapse_all();
                                cx.notify();
                            })),
                    ),
            )
    }

    fn render_inline_input(&self, edit: &InlineEdit, depth: usize, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .w_full()
            .pl(px((depth * 14 + 8) as f32))
            .pr_1()
            .py_0p5()
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" {
                    this.cancel_inline_edit(cx);
                }
            }))
            .child(Input::new(&edit.state).xsmall())
    }

    fn render_row(&self, row: TreeRow, idx: usize, cx: &mut Context<Self>) -> impl IntoElement {
        let is_selected = self.service.selected() == Some(row.path.as_path());
        let is_renaming = matches!(
            &self.inline_edit,
            Some(InlineEdit {
                kind: InlineEditKind::Rename(p),
                ..
            }) if p == &row.path
        );

        if is_renaming && let Some(edit) = &self.inline_edit {
            return self.render_inline_input(edit, row.depth, cx).into_any_element();
        }

        let path_for_click = row.path.clone();
        let path_for_menu = row.path.clone();
        let is_dir = row.is_dir;
        let chevron = if row.is_dir {
            if row.is_expanded {
                Some(IconName::ChevronDown)
            } else {
                Some(IconName::ChevronRight)
            }
        } else {
            None
        };
        let icon = if row.is_dir {
            if row.is_expanded {
                IconName::FolderOpen
            } else {
                IconName::Folder
            }
        } else {
            IconName::File
        };

        let view_entity = cx.entity().clone();
        let row_id = SharedString::from(format!("ft-row-{idx}"));
        let mut el = div()
            .id(row_id)
            .w_full()
            .flex()
            .flex_row()
            .items_center()
            .gap_1()
            .pl(px((row.depth * 14 + 4) as f32))
            .pr_1()
            .py_0p5()
            .rounded_sm()
            .cursor_pointer()
            .bg(if is_selected {
                rgb(0x313244)
            } else {
                rgb(0x1e1e2e)
            })
            .hover(|s| s.bg(rgb(0x45475a)))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.service.select(Some(path_for_click.clone()));
                if is_dir {
                    this.error_msg = this.service.toggle_expand(&path_for_click).err();
                } else {
                    let p = path_for_click.to_string_lossy().into_owned();
                    this.publish(ACTION_CODING_FILE_TREE_FILE_SELECTED, p);
                }
                cx.notify();
            }));

        if let Some(ch) = chevron {
            el = el.child(ch);
        } else {
            el = el.child(div().w(px(14.0)));
        }

        el = el
            .child(icon)
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(0xcdd6f4))
                    .truncate()
                    .child(row.name.clone()),
            );

        let name_for_rename = row.name;
        el.context_menu(move |menu, _, _| {
            let p_new_file = path_for_menu.clone();
            let p_new_folder = path_for_menu.clone();
            let p_rename = path_for_menu.clone();
            let p_delete = path_for_menu.clone();
            let rename_init = name_for_rename.clone();
            let v1 = view_entity.clone();
            let v2 = view_entity.clone();
            let v3 = view_entity.clone();
            let v4 = view_entity.clone();

            menu.item(
                gpui_component::menu::PopupMenuItem::new("New File").on_click(
                    move |_, window, cx| {
                        v1.update(cx, |this, cx| {
                            this.service.select(Some(p_new_file.clone()));
                            this.start_inline_edit(InlineEditKind::NewFile, "", window, cx);
                        });
                    },
                ),
            )
            .item(
                gpui_component::menu::PopupMenuItem::new("New Folder").on_click(
                    move |_, window, cx| {
                        v2.update(cx, |this, cx| {
                            this.service.select(Some(p_new_folder.clone()));
                            this.start_inline_edit(InlineEditKind::NewFolder, "", window, cx);
                        });
                    },
                ),
            )
            .separator()
            .item(
                gpui_component::menu::PopupMenuItem::new("Rename").on_click(
                    move |_, window, cx| {
                        v3.update(cx, |this, cx| {
                            this.start_inline_edit(
                                InlineEditKind::Rename(p_rename.clone()),
                                &rename_init,
                                window,
                                cx,
                            );
                        });
                    },
                ),
            )
            .item(
                gpui_component::menu::PopupMenuItem::new("Delete").on_click(
                    move |_, window, cx| {
                        v4.update(cx, |this, cx| {
                            this.confirm_delete(p_delete.clone(), window, cx);
                        });
                    },
                ),
            )
        })
        .into_any_element()
    }
}

impl gpui::Render for FileTreeView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.service.root().is_none() {
            return div()
                .size_full()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .p_2()
                .child(
                    Button::new("ft-open-project")
                        .label("Open Project")
                        .small()
                        .on_click(cx.listener(|this, _, _, _| {
                            this.publish(
                                ACTION_RENDER_BUTTON_CLICKED,
                                ACTION_CODING_PROJECT_OPEN.to_string(),
                            );
                        })),
                );
        }

        let rows = self.service.visible_rows();
        let mut container = div()
            .size_full()
            .flex()
            .flex_col()
            .gap_0p5()
            .child(self.render_header(cx));

        if let Some(err) = &self.error_msg {
            container = container.child(
                div()
                    .px_1()
                    .text_xs()
                    .text_color(rgb(0xf38ba8))
                    .child(err.clone()),
            );
        }

        if let Some(edit) = &self.inline_edit
            && matches!(
                edit.kind,
                InlineEditKind::NewFile | InlineEditKind::NewFolder
            )
        {
            container = container.child(self.render_inline_input(edit, 0, cx));
        }

        for (idx, row) in rows.into_iter().enumerate() {
            container = container.child(self.render_row(row, idx, cx));
        }

        container
    }
}
