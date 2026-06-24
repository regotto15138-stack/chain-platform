use crate::app_config::AppConfig;
use std::sync::Arc;

#[derive(Clone)]
pub struct ComponentContext {
    pub config: Arc<AppConfig>,
}

impl ComponentContext {
    pub fn new(config: Arc<AppConfig>) -> Self {
        Self { config }
    }
}
