pub mod blockchain;
pub mod consensus;
pub mod crypto;
pub mod database;
pub mod errors;
pub mod governance;
pub mod network;
pub mod p2p;
pub mod staking;
pub mod token;
pub mod bridge;
pub mod api;
pub mod config;
pub mod metrics;

#[cfg(test)]
mod tests {
    mod network_test;
}

pub use blockchain::BeaverNetwork;
pub use errors::Error;
pub use config::Config;

// Re-export commonly used types
pub use token::{BeaverToken, Address};
pub use consensus::{Validator, ConsensusEngine};
pub use governance::{GovernanceProposal, VoteType};
pub use staking::{StakingPosition, StakingEngine};
pub use bridge::{BridgeTransfer, BridgeValidator};
pub use network::NetworkNode;

/// Main entry point for Beaver Network
pub struct BeaverNetworkApp {
    pub network: BeaverNetwork,
    pub api_server: api::ApiServer,
    pub metrics_server: metrics::MetricsServer,
}

impl BeaverNetworkApp {
    pub async fn new(config: Config) -> Result<Self, Error> {
        let network = BeaverNetwork::new(config.clone())?;
        let api_server = api::ApiServer::new(network.clone());
        let metrics_server = metrics::MetricsServer::new();
        
        Ok(Self {
            network,
            api_server,
            metrics_server,
        })
    }
    
    pub async fn start(&mut self) -> Result<(), Error> {
        tracing::info!("Starting Beaver Network...");
        
        // Start metrics server
        self.metrics_server.start().await?;
        
        // Start API server
        self.api_server.start().await?;
        
        // Start network node
        self.network.start().await?;
        
        tracing::info!("Beaver Network started successfully");
        Ok(())
    }
    
    pub async fn stop(&mut self) -> Result<(), Error> {
        tracing::info!("Stopping Beaver Network...");
        
        self.network.stop().await?;
        self.api_server.stop().await?;
        self.metrics_server.stop().await?;
        
        tracing::info!("Beaver Network stopped successfully");
        Ok(())
    }
} 