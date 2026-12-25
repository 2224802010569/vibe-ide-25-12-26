use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, RwLock};

#[derive(Debug, Clone)]
pub struct SharedEnvelope {
    pub id: u64,
    pub uc_id: String,
    pub source: String,
    pub action: String,
    pub payload: String,
}

impl From<coding::bus::Envelope> for SharedEnvelope {
    fn from(e: coding::bus::Envelope) -> Self {
        Self {
            id: e.id,
            uc_id: e.uc_id,
            source: e.source,
            action: e.action,
            payload: e.payload,
        }
    }
}

impl From<render::bus::Envelope> for SharedEnvelope {
    fn from(e: render::bus::Envelope) -> Self {
        Self {
            id: e.id,
            uc_id: e.uc_id,
            source: e.source,
            action: e.action,
            payload: e.payload,
        }
    }
}

impl From<&SharedEnvelope> for coding::bus::Envelope {
    fn from(e: &SharedEnvelope) -> Self {
        Self {
            id: e.id,
            uc_id: e.uc_id.clone(),
            source: e.source.clone(),
            action: e.action.clone(),
            payload: e.payload.clone(),
        }
    }
}

impl From<&SharedEnvelope> for render::bus::Envelope {
    fn from(e: &SharedEnvelope) -> Self {
        Self {
            id: e.id,
            uc_id: e.uc_id.clone(),
            source: e.source.clone(),
            action: e.action.clone(),
            payload: e.payload.clone(),
        }
    }
}

/// Central event bus connecting independent module crates.
pub struct EventBus {
    coding_handlers: RwLock<Vec<coding::EventHandler>>,
    render_handlers: RwLock<Vec<render::EventHandler>>,
    queue: Mutex<VecDeque<SharedEnvelope>>,
    dispatching: AtomicBool,
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}

impl EventBus {
    pub fn new() -> Self {
        Self {
            coding_handlers: RwLock::new(Vec::new()),
            render_handlers: RwLock::new(Vec::new()),
            queue: Mutex::new(VecDeque::new()),
            dispatching: AtomicBool::new(false),
        }
    }

    pub fn add_coding_handlers(&self, handlers: Vec<coding::EventHandler>) {
        if let Ok(mut guard) = self.coding_handlers.write() {
            guard.extend(handlers);
        }
    }

    pub fn add_render_handlers(&self, handlers: Vec<render::EventHandler>) {
        if let Ok(mut guard) = self.render_handlers.write() {
            guard.extend(handlers);
        }
    }

    pub fn publish_shared(&self, event: SharedEnvelope) {
        if let Ok(mut queue) = self.queue.lock() {
            queue.push_back(event);
        }

        if self
            .dispatching
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            return;
        }

        loop {
            let next = match self.queue.lock() {
                Ok(mut queue) => queue.pop_front(),
                Err(_) => None,
            };

            let Some(ev) = next else {
                self.dispatching.store(false, Ordering::Release);
                break;
            };

            self.dispatch_one(&ev);
        }
    }

    fn dispatch_one(&self, event: &SharedEnvelope) {
        let coding_ev = coding::bus::Envelope::from(event);
        if let Ok(handlers) = self.coding_handlers.read() {
            for handler in handlers.iter() {
                handler(&coding_ev);
            }
        }

        let render_ev = render::bus::Envelope::from(event);
        if let Ok(handlers) = self.render_handlers.read() {
            for handler in handlers.iter() {
                handler(&render_ev);
            }
        }
    }
}

impl coding::bus::Bus for EventBus {
    fn publish(&self, event: coding::bus::Envelope) {
        self.publish_shared(event.into());
    }
}

impl render::bus::Bus for EventBus {
    fn publish(&self, event: render::bus::Envelope) {
        self.publish_shared(event.into());
    }
}
