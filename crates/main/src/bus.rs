use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, RwLock};

use contracts::{Bus, Envelope, EventHandler};

/// Central event bus connecting independent module crates via `contracts::Envelope`.
pub struct EventBus {
    handlers: RwLock<Vec<EventHandler>>,
    queue: Mutex<VecDeque<Envelope>>,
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
            handlers: RwLock::new(Vec::new()),
            queue: Mutex::new(VecDeque::new()),
            dispatching: AtomicBool::new(false),
        }
    }

    pub fn add_handlers(&self, handlers: Vec<EventHandler>) {
        if let Ok(mut guard) = self.handlers.write() {
            guard.extend(handlers);
        }
    }

    fn dispatch_one(&self, event: &Envelope) {
        if let Ok(handlers) = self.handlers.read() {
            for handler in handlers.iter() {
                handler(event);
            }
        }
    }

    fn pop_next(&self) -> Option<Envelope> {
        let mut queue = self.queue.lock().ok()?;
        let next = queue.pop_front();
        if next.is_none() {
            self.dispatching.store(false, Ordering::Release);
        }
        next
    }
}

impl Bus for EventBus {
    fn publish(&self, event: Envelope) {
        if let Ok(mut queue) = self.queue.lock() {
            queue.push_back(event);
        }

        loop {
            if self
                .dispatching
                .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
                .is_err()
            {
                return;
            }

            while let Some(ev) = self.pop_next() {
                self.dispatch_one(&ev);
            }

            // Re-check queue in case another thread pushed right before dispatching cleared.
            let has_more = self
                .queue
                .lock()
                .map(|q| !q.is_empty())
                .unwrap_or(false);
            if !has_more {
                return;
            }
        }
    }
}
