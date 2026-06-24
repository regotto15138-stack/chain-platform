use std::collections::HashMap;
use std::sync::Arc;

use crate::app_config::AppConfig;
use crate::context::ComponentContext;
use crate::dependency_graph::DependencyGraph;
use crate::registry::ComponentRegistry;
use anyhow::Result;

pub struct Bootstrap {
    registry: ComponentRegistry,
}

impl Bootstrap {
    pub fn new() -> Self {
        Self {
            registry: ComponentRegistry::new(),
        }
    }

    pub fn registry_mut(&mut self) -> &mut ComponentRegistry {
        &mut self.registry
    }

    pub fn start(self, config: AppConfig) -> Result<()> {
        let ctx = ComponentContext::new(Arc::new(config));

        let mut components = self.registry.build_components()?;
        let order = DependencyGraph::sort(&components)?;

        println!("start order {:?}", order);
        let mut component_map = HashMap::new();

        for component in components {
            component_map.insert(component.name().to_string(), component);
        }
        for name in &order {
            let component = component_map.get_mut(name).unwrap();

            component.init(&ctx)?;
        }

        for name in &order {
            let component = component_map.get_mut(name).unwrap();

            component.start()?;
        }
        println!("Framework Started");

        Ok(())
    }
}
