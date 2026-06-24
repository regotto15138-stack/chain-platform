use clap::Parser;

#[derive(Debug, Parser)]
#[command(author, version, about)]
pub struct CliArgs {
    #[arg(long)]
    pub rpc_port: Option<u16>,

    #[arg(long)]
    pub network_port: Option<u16>,

    #[arg(long)]
    pub data_dir: Option<String>,

    #[arg(long)]
    pub chain_id: Option<u64>,

    #[arg(long)]
    pub node_name: Option<String>,
}
