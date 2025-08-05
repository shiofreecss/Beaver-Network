use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub network: NetworkConfig,
    pub consensus: ConsensusConfig,
    pub database: DatabaseConfig,
    pub api: ApiConfig,
    pub metrics: MetricsConfig,
    pub bridge: BridgeConfig,
    pub governance: GovernanceConfig,
    pub staking: StakingConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConfig {
    pub chain_id: String,
    pub listen_addr: String,
    pub peers: Vec<String>,
    pub max_peers: u32,
    pub block_time: u64,
    pub max_block_size: usize,
    pub validator_count: u32,
    pub backup_validator_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsensusConfig {
    pub consensus_type: String,
    pub min_validator_stake: u64,
    pub block_timeout: u64,
    pub max_block_time: u64,
    pub finality_threshold: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub data_dir: PathBuf,
    pub max_open_files: u32,
    pub cache_size: usize,
    pub write_buffer_size: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiConfig {
    pub listen_addr: String,
    pub cors_origins: Vec<String>,
    pub max_request_size: usize,
    pub rate_limit: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsConfig {
    pub enabled: bool,
    pub listen_addr: String,
    pub collection_interval: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BridgeConfig {
    pub enabled: bool,
    pub min_signatures: u32,
    pub bridge_timeout: u64,
    pub max_transfer_amount: u64,
    pub supported_chains: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GovernanceConfig {
    pub min_proposal_voting_power: u64,
    pub proposal_delay: u64,
    pub voting_period: u64,
    pub quorum_percentage: u32,
    pub execution_delay: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StakingConfig {
    pub min_stake_amount: u64,
    pub min_lock_period: u64,
    pub max_lock_period: u64,
    pub reward_rate: f64,
    pub commission_rate: f64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            network: NetworkConfig {
                chain_id: "beaver-mainnet-1".to_string(),
                listen_addr: "0.0.0.0:26656".to_string(),
                peers: vec![],
                max_peers: 50,
                block_time: 2,
                max_block_size: 8 * 1024 * 1024, // 8MB
                validator_count: 21,
                backup_validator_count: 100,
            },
            consensus: ConsensusConfig {
                consensus_type: "bft".to_string(),
                min_validator_stake: 1_000_000,
                block_timeout: 10,
                max_block_time: 5,
                finality_threshold: 14, // 2/3 of 21 validators
            },
            database: DatabaseConfig {
                data_dir: PathBuf::from("./data"),
                max_open_files: 1000,
                cache_size: 1024 * 1024 * 1024, // 1GB
                write_buffer_size: 64 * 1024 * 1024, // 64MB
            },
            api: ApiConfig {
                listen_addr: "0.0.0.0:8080".to_string(),
                cors_origins: vec!["*".to_string()],
                max_request_size: 10 * 1024 * 1024, // 10MB
                rate_limit: 1000,
            },
            metrics: MetricsConfig {
                enabled: true,
                listen_addr: "0.0.0.0:9090".to_string(),
                collection_interval: 15,
            },
            bridge: BridgeConfig {
                enabled: true,
                min_signatures: 15, // 2/3 of 21 validators
                bridge_timeout: 3600, // 1 hour
                max_transfer_amount: 1_000_000_000, // 1B BEAVER
                supported_chains: vec![
                    "ethereum".to_string(),
                    "polygon".to_string(),
                    "arbitrum".to_string(),
                    "optimism".to_string(),
                    "solana".to_string(),
                    "sui".to_string(),
                ],
            },
            governance: GovernanceConfig {
                min_proposal_voting_power: 100_000,
                proposal_delay: 86400, // 1 day
                voting_period: 604800, // 7 days
                quorum_percentage: 40,
                execution_delay: 86400, // 1 day
            },
            staking: StakingConfig {
                min_stake_amount: 10_000,
                min_lock_period: 86400, // 1 day
                max_lock_period: 31536000, // 1 year
                reward_rate: 0.05, // 5% APY
                commission_rate: 0.10, // 10% commission
            },
        }
    }
}

impl Config {
    pub fn load_from_file(path: &str) -> crate::Result<Self> {
        let config_str = std::fs::read_to_string(path)
            .map_err(|e| crate::Error::Config(format!("Failed to read config file: {}", e)))?;
        
        let config: Config = toml::from_str(&config_str)
            .map_err(|e| crate::Error::Config(format!("Failed to parse config file: {}", e)))?;
        
        Ok(config)
    }
    
    pub fn save_to_file(&self, path: &str) -> crate::Result<()> {
        let config_str = toml::to_string_pretty(self)
            .map_err(|e| crate::Error::Config(format!("Failed to serialize config: {}", e)))?;
        
        std::fs::write(path, config_str)
            .map_err(|e| crate::Error::Config(format!("Failed to write config file: {}", e)))?;
        
        Ok(())
    }
    
    pub fn validate(&self) -> crate::Result<()> {
        // Validate network config
        if self.network.validator_count == 0 {
            return Err(crate::Error::Config("Validator count must be greater than 0".to_string()));
        }
        
        if self.network.block_time == 0 {
            return Err(crate::Error::Config("Block time must be greater than 0".to_string()));
        }
        
        // Validate consensus config
        if self.consensus.min_validator_stake == 0 {
            return Err(crate::Error::Config("Minimum validator stake must be greater than 0".to_string()));
        }
        
        // Validate bridge config
        if self.bridge.enabled && self.bridge.min_signatures == 0 {
            return Err(crate::Error::Config("Minimum signatures must be greater than 0".to_string()));
        }
        
        // Validate governance config
        if self.governance.quorum_percentage > 100 {
            return Err(crate::Error::Config("Quorum percentage cannot exceed 100".to_string()));
        }
        
        // Validate staking config
        if self.staking.min_stake_amount == 0 {
            return Err(crate::Error::Config("Minimum stake amount must be greater than 0".to_string()));
        }
        
        if self.staking.min_lock_period >= self.staking.max_lock_period {
            return Err(crate::Error::Config("Minimum lock period must be less than maximum lock period".to_string()));
        }
        
        Ok(())
    }
} 