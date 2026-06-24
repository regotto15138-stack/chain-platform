use std::collections::HashMap;

use crate::component::Component;
use anyhow::Result;

pub type ComponentFactory = Box<dyn Fn() -> Box<dyn Component> + Send + Sync>;

pub struct ComponentRegistry {
    factories: HashMap<String, ComponentFactory>,
}

impl ComponentRegistry {
    pub fn new() -> Self {
        Self {
            factories: HashMap::new(),
        }
    }

    pub fn register<F>(&mut self, name: &str, factory: F)
    where
        F: Fn() -> Box<dyn Component> + Send + Sync + 'static,
    {
        self.factories.insert(name.to_string(), Box::new(factory));
    }

    pub fn build_components(&self) -> Result<Vec<Box<dyn Component>>> {
        let mut components = vec![];

        for factory in self.factories.values() {
            components.push(factory());
        }

        Ok(components)
    }

    pub fn factories(&self) -> &HashMap<String, ComponentFactory> {
        &self.factories
    }

}
