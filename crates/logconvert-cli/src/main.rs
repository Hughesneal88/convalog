//! Command-line interface for LogConvert

use anyhow::Result;
use clap::Parser;
use logconvert_cli::commands::{Args, Commands};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    if args.verbose {
        tracing_subscriber::registry()
            .with(tracing_subscriber::fmt::layer())
            .with(tracing_subscriber::EnvFilter::new("info"))
            .init();
    }

    args.command.execute().await
}
