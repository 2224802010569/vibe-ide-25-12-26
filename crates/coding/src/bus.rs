/// Standard event envelope: `{id, uc_id, source, payload}` with `module.action`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Envelope {
    pub id: u64,
    pub uc_id: String,
    pub source: String,
    pub action: String,
    pub payload: String,
}

/// Event bus abstraction used by `coding` use cases.
pub trait Bus: Send + Sync {
    fn publish(&self, event: Envelope);
}
