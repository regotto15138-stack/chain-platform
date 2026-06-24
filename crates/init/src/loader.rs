use anyhow::Result;
use config::{Config, Environment, File};

use super::app_config::AppConfig;
use super::cli::CliArgs;

pub struct ConfigLoader;

impl ConfigLoader {
    pub fn load(cli: &CliArgs) -> Result<AppConfig> {
        let builder = Config::builder()
            .add_source(File::with_name("app/src/resources/application").required(false))
            .add_source(Environment::with_prefix("APP").separator("__"));

        let settings = builder.build()?;

        let mut cfg: AppConfig = settings.try_deserialize()?;

        Self::merge_cli(&mut cfg, cli);

        Ok(cfg)
    }

    fn merge_cli(cfg: &mut AppConfig, cli: &CliArgs) {
        if let Some(port) = cli.rpc_port {
            cfg.rpc.port = port;
        }

        if let Some(dir) = &cli.data_dir {
            cfg.storage.path = dir.clone();
        }
    }
}
