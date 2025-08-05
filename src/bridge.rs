use crate::{Address, config::BridgeConfig, crypto::Signature};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tokio::sync::RwLock;
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BridgeTransfer {
    pub transfer_id: [u8; 32],
    pub source_chain: String,
    pub target_chain: String,
    pub sender: Address,
    pub recipient: Address,
    pub amount: u64,
    pub status: TransferStatus,
    pub created_at: u64,
    pub executed_at: Option<u64>,
    pub validator_signatures: Vec<Signature>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TransferStatus {
    Pending,
    Executed,
    Cancelled,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BridgeValidator {
    pub address: Address,
    pub stake_amount: u64,
    pub reputation_score: u32,
    pub is_active: bool,
    pub last_activity: u64,
}

#[derive(Debug, Clone)]
pub struct BridgeEngine {
    pub config: BridgeConfig,
    pub validators: Arc<RwLock<HashMap<Address, BridgeValidator>>>,
    pub transfers: Arc<RwLock<HashMap<[u8; 32], BridgeTransfer>>>,
    pub transfer_count: Arc<RwLock<u64>>,
}

impl BridgeEngine {
    pub fn new(config: BridgeConfig) -> Self {
        Self {
            config,
            validators: Arc::new(RwLock::new(HashMap::new())),
            transfers: Arc::new(RwLock::new(HashMap::new())),
            transfer_count: Arc::new(RwLock::new(0)),
        }
    }
    
    pub async fn initiate_transfer(
        &self,
        source_chain: String,
        target_chain: String,
        sender: Address,
        recipient: Address,
        amount: u64,
    ) -> crate::Result<[u8; 32]> {
        if !self.config.enabled {
            return Err(crate::Error::Bridge(crate::errors::BridgeError::TransferNotFound));
        }
        
        if amount == 0 {
            return Err(crate::Error::Bridge(crate::errors::BridgeError::TransferNotFound));
        }
        
        if amount > self.config.max_transfer_amount {
            return Err(crate::Error::Bridge(crate::errors::BridgeError::TransferAmountExceedsLimit));
        }
        
        if !self.config.supported_chains.contains(&source_chain) {
            return Err(crate::Error::Bridge(crate::errors::BridgeError::UnsupportedSourceChain));
        }
        
        if !self.config.supported_chains.contains(&target_chain) {
            return Err(crate::Error::Bridge(crate::errors::BridgeError::UnsupportedTargetChain));
        }
        
        let transfer_id = self.generate_transfer_id(
            &source_chain,
            &target_chain,
            &sender,
            &recipient,
            amount,
        );
        
        let transfer = BridgeTransfer {
            transfer_id,
            source_chain,
            target_chain,
            sender,
            recipient,
            amount,
            status: TransferStatus::Pending,
            created_at: chrono::Utc::now().timestamp() as u64,
            executed_at: None,
            validator_signatures: Vec::new(),
        };
        
        {
            let mut transfers = self.transfers.write().await;
            transfers.insert(transfer_id, transfer);
        }
        
        {
            let mut count = self.transfer_count.write().await;
            *count += 1;
        }
        
        tracing::info!("Initiated bridge transfer {}: {} -> {} ({} tokens)", 
            hex::encode(transfer_id), source_chain, target_chain, amount);
        
        Ok(transfer_id)
    }
    
    pub async fn execute_transfer(
        &self,
        transfer_id: [u8; 32],
        signatures: Vec<Signature>,
    ) -> crate::Result<()> {
        let transfer = {
            let transfers = self.transfers.read().await;
            transfers.get(&transfer_id).cloned()
        };
        
        let transfer = transfer.ok_or(crate::Error::Bridge(crate::errors::BridgeError::TransferNotFound))?;
        
        if transfer.status != TransferStatus::Pending {
            return Err(crate::Error::Bridge(crate::errors::BridgeError::TransferAlreadyProcessed));
        }
        
        if signatures.len() < self.config.min_signatures as usize {
            return Err(crate::Error::Bridge(crate::errors::BridgeError::InsufficientSignatures));
        }
        
        // Validate signatures
        for signature in &signatures {
            if !self.validate_signature(&transfer_id, signature).await? {
                return Err(crate::Error::Bridge(crate::errors::BridgeError::InvalidSignature));
            }
        }
        
        // Execute the transfer
        {
            let mut transfers = self.transfers.write().await;
            if let Some(transfer) = transfers.get_mut(&transfer_id) {
                transfer.status = TransferStatus::Executed;
                transfer.executed_at = Some(chrono::Utc::now().timestamp() as u64);
                transfer.validator_signatures = signatures;
            }
        }
        
        // Mint tokens on target chain (in a real implementation, this would call the target chain)
        self.mint_tokens_on_target_chain(&transfer.target_chain, &transfer.recipient, transfer.amount).await?;
        
        tracing::info!("Executed bridge transfer {} to {}", hex::encode(transfer_id), transfer.target_chain);
        Ok(())
    }
    
    pub async fn cancel_transfer(&self, transfer_id: [u8; 32]) -> crate::Result<()> {
        let transfer = {
            let transfers = self.transfers.read().await;
            transfers.get(&transfer_id).cloned()
        };
        
        let transfer = transfer.ok_or(crate::Error::Bridge(crate::errors::BridgeError::TransferNotFound))?;
        
        if transfer.status != TransferStatus::Pending {
            return Err(crate::Error::Bridge(crate::errors::BridgeError::TransferAlreadyProcessed));
        }
        
        let current_time = chrono::Utc::now().timestamp() as u64;
        if current_time - transfer.created_at < self.config.bridge_timeout {
            return Err(crate::Error::Bridge(crate::errors::BridgeError::TransferNotExpired));
        }
        
        // Cancel the transfer
        {
            let mut transfers = self.transfers.write().await;
            if let Some(transfer) = transfers.get_mut(&transfer_id) {
                transfer.status = TransferStatus::Cancelled;
            }
        }
        
        // Refund tokens to sender
        self.refund_tokens(&transfer.sender, transfer.amount).await?;
        
        tracing::info!("Cancelled bridge transfer {}", hex::encode(transfer_id));
        Ok(())
    }
    
    pub async fn add_validator(&self, address: Address, stake_amount: u64) -> crate::Result<()> {
        let validator = BridgeValidator {
            address: address.clone(),
            stake_amount,
            reputation_score: 100,
            is_active: true,
            last_activity: chrono::Utc::now().timestamp() as u64,
        };
        
        {
            let mut validators = self.validators.write().await;
            validators.insert(address, validator);
        }
        
        Ok(())
    }
    
    pub async fn remove_validator(&self, address: &Address) -> crate::Result<()> {
        {
            let mut validators = self.validators.write().await;
            validators.remove(address);
        }
        
        Ok(())
    }
    
    pub async fn validate_transfer(&self, transfer: &BridgeTransfer) -> crate::Result<bool> {
        if transfer.amount == 0 {
            return Err(crate::Error::Bridge(crate::errors::BridgeError::TransferNotFound));
        }
        
        if transfer.sender == transfer.recipient {
            return Err(crate::Error::Bridge(crate::errors::BridgeError::TransferNotFound));
        }
        
        if transfer.amount > self.config.max_transfer_amount {
            return Err(crate::Error::Bridge(crate::errors::BridgeError::TransferAmountExceedsLimit));
        }
        
        if !self.config.supported_chains.contains(&transfer.source_chain) {
            return Err(crate::Error::Bridge(crate::errors::BridgeError::UnsupportedSourceChain));
        }
        
        if !self.config.supported_chains.contains(&transfer.target_chain) {
            return Err(crate::Error::Bridge(crate::errors::BridgeError::UnsupportedTargetChain));
        }
        
        Ok(true)
    }
    
    pub async fn sign_transfer(&self, validator: Address, transfer_id: [u8; 32]) -> crate::Result<Signature> {
        let validator_info = {
            let validators = self.validators.read().await;
            validators.get(&validator).cloned()
        };
        
        let validator_info = validator_info.ok_or(crate::Error::Bridge(crate::errors::BridgeError::ValidatorInactive))?;
        
        if !validator_info.is_active {
            return Err(crate::Error::Bridge(crate::errors::BridgeError::ValidatorInactive));
        }
        
        if validator_info.stake_amount < 1_000_000 {
            return Err(crate::Error::Bridge(crate::errors::BridgeError::InsufficientStake));
        }
        
        // In a real implementation, this would create an actual signature
        // For now, we'll create a dummy signature
        let signature = Signature::from_bytes(&[0u8; 64])
            .map_err(|_| crate::Error::Bridge(crate::errors::BridgeError::InvalidSignature))?;
        
        // Update validator activity
        {
            let mut validators = self.validators.write().await;
            if let Some(validator_info) = validators.get_mut(&validator) {
                validator_info.last_activity = chrono::Utc::now().timestamp() as u64;
            }
        }
        
        Ok(signature)
    }
    
    fn generate_transfer_id(
        &self,
        source_chain: &str,
        target_chain: &str,
        sender: &Address,
        recipient: &Address,
        amount: u64,
    ) -> [u8; 32] {
        let mut data = Vec::new();
        data.extend_from_slice(source_chain.as_bytes());
        data.extend_from_slice(target_chain.as_bytes());
        data.extend_from_slice(&sender.to_bytes());
        data.extend_from_slice(&recipient.to_bytes());
        data.extend_from_slice(&amount.to_le_bytes());
        data.extend_from_slice(&(chrono::Utc::now().timestamp() as u64).to_le_bytes());
        
        crate::crypto::hash_data(&data)
    }
    
    async fn validate_signature(&self, message: &[u8; 32], signature: &Signature) -> crate::Result<bool> {
        // In a real implementation, this would verify the signature
        // For now, we'll just return true
        Ok(true)
    }
    
    async fn mint_tokens_on_target_chain(&self, target_chain: &str, recipient: &Address, amount: u64) -> crate::Result<()> {
        // In a real implementation, this would call the target chain's API
        tracing::info!("Minting {} tokens on {} for {}", amount, target_chain, recipient);
        Ok(())
    }
    
    async fn refund_tokens(&self, sender: &Address, amount: u64) -> crate::Result<()> {
        // In a real implementation, this would refund tokens to the sender
        tracing::info!("Refunding {} tokens to {}", amount, sender);
        Ok(())
    }
    
    pub async fn get_transfer(&self, transfer_id: [u8; 32]) -> Option<BridgeTransfer> {
        let transfers = self.transfers.read().await;
        transfers.get(&transfer_id).cloned()
    }
    
    pub async fn get_pending_transfers(&self) -> Vec<BridgeTransfer> {
        let transfers = self.transfers.read().await;
        
        transfers.values()
            .filter(|t| matches!(t.status, TransferStatus::Pending))
            .cloned()
            .collect()
    }
    
    pub async fn get_transfer_count(&self) -> u64 {
        let count = self.transfer_count.read().await;
        *count
    }
    
    pub async fn get_validator_count(&self) -> usize {
        let validators = self.validators.read().await;
        validators.len()
    }
    
    pub async fn get_active_validator_count(&self) -> usize {
        let validators = self.validators.read().await;
        validators.values().filter(|v| v.is_active).count()
    }
} 