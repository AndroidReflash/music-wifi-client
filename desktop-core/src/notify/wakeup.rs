use std::sync::Arc;

pub type Wakeup = Arc<dyn Fn() + Send + Sync>;
