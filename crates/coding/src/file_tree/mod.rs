pub mod service;
pub mod ui;

#[cfg(test)]
mod tests;

use std::path::PathBuf;
use std::sync::Arc;

use contracts::{ACTION_CODING_PROJECT_OPENED, Bus, CONTAINER_EXPLORER, Envelope};
use gpui::AppContext as _;
use ui_api::{BuiltView, Contribution, Region, Registry, RegistryError, ViewContainer, ViewDescriptor};

use ui::FileTreeView;

fn always() -> bool {
    true
}

/// Registers the `Explorer` container and `file_tree` view into `Registry`.
pub fn register_ui(
    registry: &mut Registry,
    bus: Arc<dyn Bus>,
    root_rx: async_channel::Receiver<PathBuf>,
) -> Result<(), RegistryError> {
    registry.add(Contribution::Container(ViewContainer {
        id: CONTAINER_EXPLORER.to_string(),
        title: "Explorer".to_string(),
        location: Region::PrimarySideBar,
        order: 10,
        when: always,
    }))?;

    registry.add(Contribution::View(ViewDescriptor {
        id: "coding.file_tree.view".to_string(),
        container: CONTAINER_EXPLORER.to_string(),
        title: "Files".to_string(),
        order: 10,
        when: always,
        build: Arc::new(move |_window, cx| {
            let bus = bus.clone();
            let rx = root_rx.clone();
            let view = cx.new(|cx| FileTreeView::new(bus, rx, cx));
            let view_for_active = view.clone();
            BuiltView {
                view: view.into(),
                set_active: Box::new(move |active, cx| {
                    view_for_active.update(cx, |v, _| v.set_active(active));
                }),
            }
        }),
    }))?;

    Ok(())
}

/// Wires `coding/file_tree` to listen for `coding.project.opened` and forward roots to the view.
pub fn register() -> (
    async_channel::Receiver<PathBuf>,
    Box<dyn Fn(&Envelope) + Send + Sync>,
) {
    let (tx, rx) = async_channel::unbounded::<PathBuf>();
    let handler = Box::new(move |envelope: &Envelope| {
        if envelope.action == ACTION_CODING_PROJECT_OPENED {
            let _ = tx.try_send(PathBuf::from(&envelope.payload));
        }
    });
    (rx, handler)
}
