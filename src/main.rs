use beaver_network::{BeaverNetworkApp, Config};
use clap::{App, Arg};
use std::path::Path;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Parse command line arguments
    let matches = App::new("Beaver Network")
        .version("1.0.0")
        .about("Beaver Network - Native blockchain for Beaver Token ecosystem")
        .arg(
            Arg::new("config")
                .short('c')
                .long("config")
                .value_name("FILE")
                .help("Path to configuration file")
                .default_value("config.toml"),
        )
        .arg(
            Arg::new("dev")
                .short('d')
                .long("dev")
                .help("Run in development mode"),
        )
        .arg(
            Arg::new("validator")
                .short('v')
                .long("validator")
                .help("Run as validator node"),
        )
        .get_matches();

    // Load configuration
    let config_path = matches.get_one::<String>("config").unwrap();
    let config = if Path::new(config_path).exists() {
        Config::load_from_file(config_path)?
    } else {
        tracing::info!("Config file not found, using default configuration");
        Config::default()
    };

    // Validate configuration
    config.validate()?;

    // Create and start the network
    let mut app = BeaverNetworkApp::new(config).await?;

    // Handle shutdown signals
    let shutdown_signal = async {
        tokio::signal::ctrl_c()
            .await
            .expect("Failed to listen for ctrl+c");
        tracing::info!("Received shutdown signal");
    };

    // Start the network
    let network_task = async {
        if let Err(e) = app.start().await {
            tracing::error!("Failed to start network: {}", e);
            return;
        }

        // Keep the network running
        loop {
            tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
        }
    };

    // Wait for either shutdown signal or network error
    tokio::select! {
        _ = shutdown_signal => {
            tracing::info!("Shutting down Beaver Network...");
            if let Err(e) = app.stop().await {
                tracing::error!("Error during shutdown: {}", e);
            }
        }
        _ = network_task => {
            tracing::error!("Network task exited");
        }
    }

    tracing::info!("Beaver Network stopped");
    Ok(())
} 