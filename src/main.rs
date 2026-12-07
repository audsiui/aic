mod cli;
mod cmd;
mod config;
mod update;

use clap::Parser;

#[tokio::main]
async fn main() {
    let cli = cli::Cli::parse();
    if let Err(err) = run(cli).await {
        eprintln!("aic: {err:#}");
        std::process::exit(1);
    }
}

async fn run(cli: cli::Cli) -> anyhow::Result<()> {
    match cli.command {
        cli::Command::Search(args) => cmd::search::run(args).await,
        cli::Command::Fetch(args) => cmd::fetch::run(args).await,
        cli::Command::Config(args) => {
            if args.init {
                cmd::config::init(args.force).await
            } else {
                cmd::config::show().await
            }
        }
        cli::Command::Patch(args) => cmd::patch::run(args),
        cli::Command::Update { force } => update::run(force),
    }
}
