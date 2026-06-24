use anyhow::Result;
use dnp_init::component::Component;
use dnp_init::context::ComponentContext;

pub struct StorageComponent;

impl StorageComponent {
    pub fn new() -> Self {
        Self
    }
}

impl Component for StorageComponent {
    fn name(&self) -> &'static str {
        "storage"
    }

    fn dependencies(&self) -> &'static [&'static str] {
        //无需依赖上层
        &[]
    }

    fn init(&mut self, ctx: &ComponentContext) -> Result<()> {
        println!("Storage init path={}", ctx.config.storage.path);

        Ok(())
    }

    
    
    fn start(&mut self) -> Result<()> {
        println!("Storage started");

        Ok(())
    }

    fn stop(&mut self) -> Result<()> {
        println!("Storage stopped");

        Ok(())
    }
}
