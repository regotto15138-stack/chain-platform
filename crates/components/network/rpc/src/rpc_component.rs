use anyhow::Result;
use dnp_init::component::Component;
use dnp_init::context::ComponentContext;

pub struct RpcComponent;

impl RpcComponent {
    pub fn new() -> Self {
        Self
    }
}

impl Component for RpcComponent {
    fn name(&self) -> &'static str {
        "rpc"
    }

    fn dependencies(&self) -> &'static [&'static str] {
        //等待 storage 加载完后加载
        &["storage"]
    }

    fn init(&mut self, ctx: &ComponentContext) -> Result<()> {
        println!("Rpc init port={}", ctx.config.rpc.port);
        Ok(())
    }

    fn start(&mut self) -> Result<()> {
        println!("Rpc started");

        Ok(())
    }

    fn stop(&mut self) -> Result<()> {
        println!("Rpc stopped");

        Ok(())
    }
}
