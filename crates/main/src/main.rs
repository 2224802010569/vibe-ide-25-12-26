mod bus;

use std::sync::Arc;

use bus::EventBus;
use contracts::{ACTION_APP_STARTED, Bus, Envelope};
use ui_api::Registry;

fn main() {
    let bus = Arc::new(EventBus::new());
    let mut registry = Registry::new();

    let (coding_handlers, file_tree_rx) = coding::register(bus.clone());
    if let Err(err) = coding::register_ui(&mut registry, bus.clone(), file_tree_rx) {
        eprintln!("failed to register coding UI: {err}");
        return;
    }

    let (render_handlers, run_ui) = match render::open_workspace(registry, None, bus.clone()) {
        Ok(res) => res,
        Err(err) => {
            eprintln!("failed to open workspace: {err}");
            return;
        }
    };

    bus.add_handlers(coding_handlers);
    bus.add_handlers(render_handlers);

    bus.publish(Envelope {
        id: 0,
        uc_id: "app.boot".to_string(),
        source: "main".to_string(),
        action: ACTION_APP_STARTED.to_string(),
        payload: String::new(),
    });

    run_ui();
}

