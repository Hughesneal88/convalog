//! Command-line interface for LogConvert

use anyhow::Result;
use clap::Parser;
use logconvert_core::{self as core};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Parser, Debug)]
#[command(name = "logconvert", version, about = "LogConvert - Video log conversion tool")]
struct Args {
    /// Input video file
    #[arg(short, long)]
    input: Option<std::path::PathBuf>,

    /// Output file
    #[arg(short, long)]
    output: Option<std::path::PathBuf>,

    /// Show video metadata
    #[arg(short, long)]
    probe: bool,

    /// Verbose output
    #[arg(short, long)]
    verbose: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    if args.verbose {
        tracing_subscriber::registry()
            .with(tracing_subscriber::fmt::layer())
            .with(tracing_subscriber::EnvFilter::new("info"))
            .init();
    }

    if let Some(input) = args.input {
        if args.probe {
            let metadata = core::probe(&input)?;
            println!("Width: {}", metadata.width);
            println!("Height: {}", metadata.height);
            println!("Bit depth: {}", metadata.bit_depth);
            if let Some(log_format) = metadata.detected_log_format {
                println!("Detected log format: {:?}", log_format);
            }
        } else {
            println!("Conversion not yet implemented");
        }
    } else {
        println!("LogConvert CLI - use --help for usage");
    }

    Ok(())
}