use crate::{Address, crypto::{TransactionHash, Transaction, Signature}};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tokio::sync::mpsc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    pub header: BlockHeader,
    pub transactions: Vec<Transaction>,
    pub validator_signatures: Vec<Signature>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockHeader {
    pub height: u64,
    pub prev_hash: [u8; 32],
    pub merkle_root: [u8; 32],
    pub timestamp: u64,
    pub proposer: Address,
    pub validator_set_hash: [u8; 32],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Validator {
    pub address: Address,
    pub public_key: Vec<u8>,
    pub stake_amount: u64,
    pub commission_rate: u32,
    pub total_delegated: u64,
    pub delegators: Vec<Address>,
    pub is_active: bool,
    pub uptime: f64,
    pub last_block_produced: u64,
    pub reputation_score: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConsensusMessage {
    ProposeBlock {
        block: Block,
        proposer: Address,
        round: u64,
    },
    PreVote {
        block_hash: [u8; 32],
        validator: Address,
        round: u64,
        signature: Signature,
    },
    PreCommit {
        block_hash: [u8; 32],
        validator: Address,
        round: u64,
        signature: Signature,
    },
    Commit {
        block_hash: [u8; 32],
        validator: Address,
        round: u64,
        signature: Signature,
    },
}

#[derive(Debug, Clone)]
pub struct ConsensusEngine {
    pub validators: HashMap<Address, Validator>,
    pub current_height: u64,
    pub current_round: u64,
    pub current_block: Option<Block>,
    pub prevotes: HashMap<[u8; 32], Vec<Signature>>,
    pub precommits: HashMap<[u8; 32], Vec<Signature>>,
    pub commits: HashMap<[u8; 32], Vec<Signature>>,
    pub config: crate::config::ConsensusConfig,
    pub message_sender: mpsc::Sender<ConsensusMessage>,
    pub message_receiver: mpsc::Receiver<ConsensusMessage>,
}

impl ConsensusEngine {
    pub fn new(config: crate::config::ConsensusConfig) -> Self {
        let (message_sender, message_receiver) = mpsc::channel(1000);
        
        Self {
            validators: HashMap::new(),
            current_height: 0,
            current_round: 0,
            current_block: None,
            prevotes: HashMap::new(),
            precommits: HashMap::new(),
            commits: HashMap::new(),
            config,
            message_sender,
            message_receiver,
        }
    }
    
    pub fn add_validator(&mut self, validator: Validator) -> crate::Result<()> {
        if validator.stake_amount < self.config.min_validator_stake {
            return Err(crate::Error::Consensus("Insufficient stake for validator".to_string()));
        }
        
        self.validators.insert(validator.address.clone(), validator);
        Ok(())
    }
    
    pub fn remove_validator(&mut self, address: &Address) -> crate::Result<()> {
        self.validators.remove(address);
        Ok(())
    }
    
    pub fn get_active_validators(&self) -> Vec<&Validator> {
        self.validators.values()
            .filter(|v| v.is_active)
            .collect()
    }
    
    pub fn get_validator_set_hash(&self) -> [u8; 32] {
        let mut validators: Vec<_> = self.validators.keys().collect();
        validators.sort();
        
        let mut data = Vec::new();
        for validator in validators {
            data.extend_from_slice(&validator.to_bytes());
        }
        
        crate::crypto::hash_data(&data)
    }
    
    pub fn propose_block(&mut self, proposer: Address, transactions: Vec<Transaction>) -> crate::Result<Block> {
        let prev_hash = if self.current_height > 0 {
            // In a real implementation, this would be the hash of the previous block
            [0u8; 32]
        } else {
            [0u8; 32]
        };
        
        let merkle_root = self.calculate_merkle_root(&transactions);
        let timestamp = chrono::Utc::now().timestamp() as u64;
        let validator_set_hash = self.get_validator_set_hash();
        
        let header = BlockHeader {
            height: self.current_height + 1,
            prev_hash,
            merkle_root,
            timestamp,
            proposer,
            validator_set_hash,
        };
        
        let block = Block {
            header,
            transactions,
            validator_signatures: Vec::new(),
        };
        
        self.current_block = Some(block.clone());
        Ok(block)
    }
    
    pub fn handle_prevote(&mut self, block_hash: [u8; 32], validator: Address, signature: Signature) -> crate::Result<bool> {
        // Verify signature
        if !self.verify_validator_signature(&validator, &block_hash, &signature)? {
            return Ok(false);
        }
        
        // Add prevote
        self.prevotes.entry(block_hash).or_insert_with(Vec::new).push(signature);
        
        // Check if we have enough prevotes
        let prevotes = self.prevotes.get(&block_hash).unwrap_or(&Vec::new());
        let active_validators = self.get_active_validators();
        let required_votes = (active_validators.len() * 2) / 3 + 1;
        
        if prevotes.len() >= required_votes {
            return Ok(true);
        }
        
        Ok(false)
    }
    
    pub fn handle_precommit(&mut self, block_hash: [u8; 32], validator: Address, signature: Signature) -> crate::Result<bool> {
        // Verify signature
        if !self.verify_validator_signature(&validator, &block_hash, &signature)? {
            return Ok(false);
        }
        
        // Add precommit
        self.precommits.entry(block_hash).or_insert_with(Vec::new).push(signature);
        
        // Check if we have enough precommits
        let precommits = self.precommits.get(&block_hash).unwrap_or(&Vec::new());
        let active_validators = self.get_active_validators();
        let required_votes = (active_validators.len() * 2) / 3 + 1;
        
        if precommits.len() >= required_votes {
            return Ok(true);
        }
        
        Ok(false)
    }
    
    pub fn handle_commit(&mut self, block_hash: [u8; 32], validator: Address, signature: Signature) -> crate::Result<bool> {
        // Verify signature
        if !self.verify_validator_signature(&validator, &block_hash, &signature)? {
            return Ok(false);
        }
        
        // Add commit
        self.commits.entry(block_hash).or_insert_with(Vec::new).push(signature);
        
        // Check if we have enough commits for finality
        let commits = self.commits.get(&block_hash).unwrap_or(&Vec::new());
        let active_validators = self.get_active_validators();
        let required_votes = self.config.finality_threshold as usize;
        
        if commits.len() >= required_votes {
            // Block is finalized
            self.finalize_block(block_hash)?;
            return Ok(true);
        }
        
        Ok(false)
    }
    
    pub fn finalize_block(&mut self, block_hash: [u8; 32]) -> crate::Result<()> {
        if let Some(block) = &self.current_block {
            if crate::crypto::hash_data(&bincode::serialize(block).unwrap()) == block_hash {
                self.current_height += 1;
                self.current_round = 0;
                self.current_block = None;
                
                // Clear consensus messages for this block
                self.prevotes.clear();
                self.precommits.clear();
                self.commits.clear();
                
                tracing::info!("Block {} finalized at height {}", hex::encode(block_hash), self.current_height);
            }
        }
        
        Ok(())
    }
    
    pub fn calculate_merkle_root(&self, transactions: &[Transaction]) -> [u8; 32] {
        if transactions.is_empty() {
            return [0u8; 32];
        }
        
        let mut hashes: Vec<[u8; 32]> = transactions.iter()
            .map(|tx| tx.hash.to_bytes())
            .collect();
        
        while hashes.len() > 1 {
            let mut new_hashes = Vec::new();
            
            for chunk in hashes.chunks(2) {
                let mut data = Vec::new();
                data.extend_from_slice(&chunk[0]);
                if chunk.len() > 1 {
                    data.extend_from_slice(&chunk[1]);
                } else {
                    data.extend_from_slice(&chunk[0]); // Duplicate for odd number
                }
                
                new_hashes.push(crate::crypto::hash_data(&data));
            }
            
            hashes = new_hashes;
        }
        
        hashes[0]
    }
    
    pub fn verify_validator_signature(&self, validator: &Address, message: &[u8], signature: &Signature) -> crate::Result<bool> {
        let validator_info = self.validators.get(validator)
            .ok_or(crate::Error::Consensus("Validator not found".to_string()))?;
        
        if !validator_info.is_active {
            return Err(crate::Error::Consensus("Validator is not active".to_string()));
        }
        
        // In a real implementation, you would verify the signature using the validator's public key
        // For now, we'll just return true
        Ok(true)
    }
    
    pub fn get_current_height(&self) -> u64 {
        self.current_height
    }
    
    pub fn get_current_round(&self) -> u64 {
        self.current_round
    }
    
    pub fn get_validator_count(&self) -> usize {
        self.validators.len()
    }
    
    pub fn get_active_validator_count(&self) -> usize {
        self.get_active_validators().len()
    }
    
    pub async fn start_consensus_loop(&mut self) -> crate::Result<()> {
        tracing::info!("Starting consensus loop");
        
        while let Some(message) = self.message_receiver.recv().await {
            match message {
                ConsensusMessage::ProposeBlock { block, proposer, round } => {
                    tracing::debug!("Received block proposal from {} at round {}", proposer, round);
                    // Handle block proposal
                },
                ConsensusMessage::PreVote { block_hash, validator, round, signature } => {
                    tracing::debug!("Received prevote from {} at round {}", validator, round);
                    if self.handle_prevote(block_hash, validator, signature)? {
                        tracing::info!("Block has enough prevotes");
                    }
                },
                ConsensusMessage::PreCommit { block_hash, validator, round, signature } => {
                    tracing::debug!("Received precommit from {} at round {}", validator, round);
                    if self.handle_precommit(block_hash, validator, signature)? {
                        tracing::info!("Block has enough precommits");
                    }
                },
                ConsensusMessage::Commit { block_hash, validator, round, signature } => {
                    tracing::debug!("Received commit from {} at round {}", validator, round);
                    if self.handle_commit(block_hash, validator, signature)? {
                        tracing::info!("Block finalized");
                    }
                },
            }
        }
        
        Ok(())
    }
    
    pub fn send_message(&self, message: ConsensusMessage) -> crate::Result<()> {
        self.message_sender.blocking_send(message)
            .map_err(|e| crate::Error::Consensus(format!("Failed to send consensus message: {}", e)))?;
        Ok(())
    }
} 