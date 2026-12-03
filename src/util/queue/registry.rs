use std::collections::HashMap;

use serde::{Serialize, de::DeserializeOwned};

use crate::util::queue::job::JobResult;

/// A registered background job: a serializable payload plus a handler.
pub trait Queueable: Serialize + DeserializeOwned + Send + 'static {
    const NAME: &'static str;

    /// Run the job.
    fn handle(self) -> JobResult;
}

type RawHandler = Box<dyn Fn(&str) -> JobResult + Send + Sync>;

#[derive(Default)]
pub struct Registry {
    handlers: HashMap<&'static str, RawHandler>,
}

impl Registry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register one job type. The name comes from `T::NAME`.
    pub fn register<T: Queueable>(&mut self) {
        self.handlers.insert(
            T::NAME,
            Box::new(|payload| {
                let job: T = serde_json::from_str(payload)?;
                job.handle()
            }),
        );
    }

    /// Run a job by name and raw database payload.
    pub fn run(&self, name: &str, payload: &str) -> JobResult {
        match self.handlers.get(name) {
            Some(handler) => handler(payload),
            None => Err(format!("handler '{name}' is not registered").into()),
        }
    }
}
