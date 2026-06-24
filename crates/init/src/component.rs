use crate::context::ComponentContext;
use anyhow::Result;

pub trait Component: Send + Sync {
    fn name(&self) -> &'static str;

    fn dependencies(&self) -> &'static [&'static str] {
        &[]
    }

    fn init(&mut self, ctx: &ComponentContext) -> Result<()>;

    fn start(&mut self) -> Result<()>;

    fn stop(&mut self) -> Result<()>;
}
