use crate::{
    Address, crypto::{Transaction, TransactionHash, KeyPair},
    consensus::{ConsensusEngine, Block, Validator},
    token::TokenManager,
    staking::StakingEngine,
    governance::GovernanceEngine,
    bridge::BridgeEngine,
    network::NetworkNode,
    database::Database,
    config::Config,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tokio::sync::RwLock;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct BeaverNetwork {
    pub config: Config,
    pub consensus: ConsensusEngine,
    pub token_manager: TokenManager,
    pub staking_engine: StakingEngine,
    pub governance_engine: GovernanceEngine,
    pub bridge_engine: BridgeEngine,
    pub network_node: NetworkNode,
    pub database: Arc<RwLock<Database>>,
    pub crypto_manager: crate::crypto::CryptoManager,
    pub mempool: Arc<RwLock<HashMap<TransactionHash, Transaction>>>,
    pub blocks: Arc<RwLock<HashMap<u64, Block>>>,
    pub is_running: Arc<RwLock<bool>>,
}

impl BeaverNetwork {
    pub fn new(config: Config) -> crate::Result<Self> {
        // Validate configuration
        config.validate()?;
        
        // Initialize database
        let database = Arc::new(RwLock::new(Database::new(&config.database)?));
        
        // Initialize consensus engine
        let consensus = ConsensusEngine::new(config.consensus.clone());
        
        // Initialize token manager with initial supply
        let initial_supply = 1_000_000_000_000_000_000u64; // 1B BEAVER tokens
        let owner = Address::default(); // Will be set to genesis validator
        let token_manager = TokenManager::new(initial_supply, owner);
        
        // Initialize staking engine
        let staking_engine = StakingEngine::new(config.staking.clone());
        
        // Initialize governance engine
        let governance_engine = GovernanceEngine::new(config.governance.clone());
        
        // Initialize bridge engine
        let bridge_engine = BridgeEngine::new(config.bridge.clone());
        
        // Initialize network node
        let network_node = NetworkNode::new(config.network.clone());
        
        // Initialize crypto manager
        let crypto_manager = crate::crypto::CryptoManager::new();
        
        Ok(Self {
            config,
            consensus,
            token_manager,
            staking_engine,
            governance_engine,
            bridge_engine,
            network_node,
            database,
            crypto_manager,
            mempool: Arc::new(RwLock::new(HashMap::new())),
            blocks: Arc::new(RwLock::new(HashMap::new())),
            is_running: Arc::new(RwLock::new(false)),
        })
    }
    
    pub async fn start(&mut self) -> crate::Result<()> {
        tracing::info!("Starting Beaver Network...");
        
        // Set running flag
        {
            let mut is_running = self.is_running.write().await;
            *is_running = true;
        }
        
        // Initialize genesis block
        self.initialize_genesis().await?;
        
        // Start network node
        self.network_node.start().await?;
        
        // Start consensus loop
        let consensus_engine = self.consensus.clone();
        tokio::spawn(async move {
            if let Err(e) = consensus_engine.start_consensus_loop().await {
                tracing::error!("Consensus loop error: {}", e);
            }
        });
        
        // Start block production loop
        let network = self.clone();
        tokio::spawn(async move {
            if let Err(e) = network.produce_blocks().await {
                tracing::error!("Block production error: {}", e);
            }
        });
        
        tracing::info!("Beaver Network started successfully");
        Ok(())
    }
    
    pub async fn stop(&mut self) -> crate::Result<()> {
        tracing::info!("Stopping Beaver Network...");
        
        // Set running flag to false
        {
            let mut is_running = self.is_running.write().await;
            *is_running = false;
        }
        
        // Stop network node
        self.network_node.stop().await?;
        
        tracing::info!("Beaver Network stopped successfully");
        Ok(())
    }
    
    pub async fn initialize_genesis(&mut self) -> crate::Result<()> {
        tracing::info!("Initializing genesis block...");
        
        // Create genesis validator
        let genesis_keypair = KeyPair::new();
        let genesis_address = genesis_keypair.get_address();
        
        // Add genesis validator to consensus
        let genesis_validator = Validator {
            address: genesis_address.clone(),
            public_key: genesis_keypair.get_public_key().as_bytes().to_vec(),
            stake_amount: self.config.consensus.min_validator_stake,
            commission_rate: 0,
            total_delegated: 0,
            delegators: vec![],
            is_active: true,
            uptime: 1.0,
            last_block_produced: 0,
            reputation_score: 100,
        };
        
        self.consensus.add_validator(genesis_validator)?;
        
        // Initialize token with genesis validator as owner
        self.token_manager = TokenManager::new(
            self.token_manager.token.get_total_supply(),
            genesis_address.clone(),
        );
        
        // Add genesis validator to staking
        self.staking_engine.add_validator(genesis_address.clone(), self.config.consensus.min_validator_stake).await?;
        
        // Create genesis block
        let genesis_block = Block {
            header: crate::consensus::BlockHeader {
                height: 0,
                prev_hash: [0u8; 32],
                merkle_root: [0u8; 32],
                timestamp: chrono::Utc::now().timestamp() as u64,
                proposer: genesis_address,
                validator_set_hash: self.consensus.get_validator_set_hash(),
            },
            transactions: vec![],
            validator_signatures: vec![],
        };
        
        // Store genesis block
        {
            let mut blocks = self.blocks.write().await;
            blocks.insert(0, genesis_block);
        }
        
        tracing::info!("Genesis block initialized");
        Ok(())
    }
    
    pub async fn produce_blocks(&self) -> crate::Result<()> {
        let block_time = self.config.network.block_time;
        
        loop {
            // Check if network is still running
            {
                let is_running = self.is_running.read().await;
                if !*is_running {
                    break;
                }
            }
            
            // Get pending transactions from mempool
            let pending_transactions = {
                let mempool = self.mempool.read().await;
                mempool.values().cloned().collect::<Vec<_>>()
            };
            
            if !pending_transactions.is_empty() {
                // Get current proposer (round-robin for now)
                let active_validators = self.consensus.get_active_validators();
                if !active_validators.is_empty() {
                    let current_height = self.consensus.get_current_height();
                    let proposer_index = (current_height as usize) % active_validators.len();
                    let proposer = active_validators[proposer_index].address.clone();
                    
                    // Propose block
                    match self.consensus.propose_block(proposer, pending_transactions) {
                        Ok(block) => {
                            tracing::info!("Proposed block at height {}", block.header.height);
                            
                            // Store block
                            {
                                let mut blocks = self.blocks.write().await;
                                blocks.insert(block.header.height, block);
                            }
                            
                            // Clear mempool for this block
                            {
                                let mut mempool = self.mempool.write().await;
                                mempool.clear();
                            }
                        },
                        Err(e) => {
                            tracing::error!("Failed to propose block: {}", e);
                        }
                    }
                }
            }
            
            // Wait for next block time
            tokio::time::sleep(tokio::time::Duration::from_secs(block_time)).await;
        }
        
        Ok(())
    }
    
    pub async fn submit_transaction(&self, transaction: Transaction) -> crate::Result<TransactionHash> {
        // Verify transaction
        if !self.crypto_manager.verify_transaction(&transaction)? {
            return Err(crate::Error::Validation("Invalid transaction signature".to_string()));
        }
        
        // Add to mempool
        {
            let mut mempool = self.mempool.write().await;
            mempool.insert(transaction.hash.clone(), transaction);
        }
        
        tracing::debug!("Transaction {} added to mempool", transaction.hash);
        Ok(transaction.hash)
    }
    
    pub async fn get_balance(&self, address: &Address) -> u64 {
        self.token_manager.get_balance(address)
    }
    
    pub async fn transfer_tokens(&self, from: Address, to: Address, amount: u64) -> crate::Result<TransactionHash> {
        self.token_manager.transfer(from, to, amount)
    }
    
    pub async fn get_block(&self, height: u64) -> Option<Block> {
        let blocks = self.blocks.read().await;
        blocks.get(&height).cloned()
    }
    
    pub async fn get_latest_block(&self) -> Option<Block> {
        let blocks = self.blocks.read().await;
        blocks.values().max_by_key(|block| block.header.height).cloned()
    }
    
    pub async fn get_block_count(&self) -> u64 {
        let blocks = self.blocks.read().await;
        blocks.len() as u64
    }
    
    pub async fn get_mempool_size(&self) -> usize {
        let mempool = self.mempool.read().await;
        mempool.len()
    }
    
    pub async fn get_network_metrics(&self) -> crate::metrics::NetworkMetrics {
        crate::metrics::NetworkMetrics {
            total_transactions: self.token_manager.transactions.len() as u64,
            active_validators: self.consensus.get_active_validator_count() as u32,
            total_staked: self.staking_engine.get_total_staked().await,
            average_block_time: self.config.network.block_time as f64,
            network_uptime: 1.0, // Will be calculated based on actual uptime
            bridge_transfers: self.bridge_engine.get_transfer_count().await,
            governance_proposals: self.governance_engine.get_proposal_count().await,
        }
    }
}

impl Clone for BeaverNetwork {
    fn clone(&self) -> Self {
        Self {
            config: self.config.clone(),
            consensus: self.consensus.clone(),
            token_manager: self.token_manager.clone(),
            staking_engine: self.staking_engine.clone(),
            governance_engine: self.governance_engine.clone(),
            bridge_engine: self.bridge_engine.clone(),
            network_node: self.network_node.clone(),
            database: self.database.clone(),
            crypto_manager: self.crypto_manager.clone(),
            mempool: self.mempool.clone(),
            blocks: self.blocks.clone(),
            is_running: self.is_running.clone(),
        }
    }
} 