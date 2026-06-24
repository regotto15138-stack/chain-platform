use dnp_network_rpc::rpc_component::RpcComponent;
use dnp_init::loader::ConfigLoader;
use dnp_init::cli::CliArgs;
use clap::Parser;
use dnp_init::bootstrap::Bootstrap;
use dnp_storage_engine::storage_component::StorageComponent;

fn main() -> anyhow::Result<()> {
    let cli = CliArgs::parse();

    let cfg = ConfigLoader::load(&cli)?;

    let mut bootstrap = Bootstrap::new();

    bootstrap
        .registry_mut()
        .register("storage", || Box::new(StorageComponent::new()));

    bootstrap
        .registry_mut()
        .register("rpc", || Box::new(RpcComponent::new()));

    bootstrap.start(cfg)?;

    Ok(())
}
