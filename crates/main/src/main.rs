mod bus;

use std::sync::Arc;

use bus::{EventBus, SharedEnvelope};

fn main() {
    let bus = Arc::new(EventBus::new());

    let coding_handlers = coding::register(bus.clone());
    let (render_handlers, run_ui) = render::register(bus.clone());

    bus.add_coding_handlers(coding_handlers);
    bus.add_render_handlers(render_handlers);

    bus.publish_shared(SharedEnvelope {
        id: 0,
        uc_id: "app.boot".to_string(),
        source: "main".to_string(),
        action: "app.started".to_string(),
        payload: String::new(),
    });

    run_ui();
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::bus::{EventBus, SharedEnvelope};

    #[test]
    fn full_bus_flow_shows_za_warudo_line_on_click() {
        let bus = Arc::new(EventBus::new());
        let observed: Arc<Mutex<Vec<(String, String)>>> = Arc::new(Mutex::new(Vec::new()));
        let observed_clone = observed.clone();

        let coding_handlers = coding::register(bus.clone());
        let (render_handlers, _run_ui) = render::register(bus.clone());

        bus.add_coding_handlers(coding_handlers);
        bus.add_render_handlers(render_handlers);
        bus.add_render_handlers(vec![Box::new(move |ev: &render::bus::Envelope| {
            if let Ok(mut guard) = observed_clone.lock() {
                guard.push((ev.action.clone(), ev.payload.clone()));
            }
        })]);

        bus.publish_shared(SharedEnvelope {
            id: 0,
            uc_id: "app.boot".to_string(),
            source: "main".to_string(),
            action: "app.started".to_string(),
            payload: String::new(),
        });

        bus.publish_shared(SharedEnvelope {
            id: 1,
            uc_id: "render.window".to_string(),
            source: "render".to_string(),
            action: "render.button_clicked".to_string(),
            payload: "za_warudo_btn".to_string(),
        });

        let events = observed.lock().expect("lock poisoned");
        assert!(events.iter().any(|(a, p)| {
            a == "coding.button_registered" && p == "za_warudo_btn|The World"
        }));
        assert!(events.iter().any(|(a, p)| {
            a == "coding.line_shown" && p == "Za Wārudo! Toki yo tomare!"
        }));
    }
}
