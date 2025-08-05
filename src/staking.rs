use crate::{Address, config::StakingConfig};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tokio::sync::RwLock;
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StakingPosition {
    pub staker: Address,
    pub amount: u64,
    pub lock_period: u64,
    pub start_time: u64,
    pub end_time: u64,
    pub rewards_claimed: u64,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Validator {
    pub address: Address,
    pub stake_amount: u64,
    pub commission_rate: u32,
    pub total_delegated: u64,
    pub delegators: Vec<Address>,
    pub is_active: bool,
    pub uptime: f64,
    pub last_block_produced: u64,
}

#[derive(Debug, Clone)]
pub struct StakingEngine {
    pub config: StakingConfig,
    pub staking_positions: Arc<RwLock<HashMap<Address, StakingPosition>>>,
    pub validators: Arc<RwLock<HashMap<Address, Validator>>>,
    pub total_staked: Arc<RwLock<u64>>,
    pub total_rewards_distributed: Arc<RwLock<u64>>,
}

impl StakingEngine {
    pub fn new(config: StakingConfig) -> Self {
        Self {
            config,
            staking_positions: Arc::new(RwLock::new(HashMap::new())),
            validators: Arc::new(RwLock::new(HashMap::new())),
            total_staked: Arc::new(RwLock::new(0)),
            total_rewards_distributed: Arc::new(RwLock::new(0)),
        }
    }
    
    pub async fn stake(&self, staker: Address, amount: u64, lock_period: u64) -> crate::Result<()> {
        if amount < self.config.min_stake_amount {
            return Err(crate::Error::Staking(crate::errors::StakingError::InsufficientStakeAmount));
        }
        
        if lock_period < self.config.min_lock_period || lock_period > self.config.max_lock_period {
            return Err(crate::Error::Staking(crate::errors::StakingError::InvalidLockPeriod));
        }
        
        let current_time = chrono::Utc::now().timestamp() as u64;
        let end_time = current_time + lock_period;
        
        let position = StakingPosition {
            staker: staker.clone(),
            amount,
            lock_period,
            start_time: current_time,
            end_time,
            rewards_claimed: 0,
            is_active: true,
        };
        
        {
            let mut positions = self.staking_positions.write().await;
            positions.insert(staker, position);
        }
        
        {
            let mut total = self.total_staked.write().await;
            *total += amount;
        }
        
        tracing::info!("Staked {} tokens for address {}", amount, staker);
        Ok(())
    }
    
    pub async fn unstake(&self, staker: Address) -> crate::Result<u64> {
        let position = {
            let positions = self.staking_positions.read().await;
            positions.get(&staker).cloned()
        };
        
        let position = position.ok_or(crate::Error::Staking(crate::errors::StakingError::NoStakingPosition))?;
        
        if !position.is_active {
            return Err(crate::Error::Staking(crate::errors::StakingError::PositionNotActive));
        }
        
        let current_time = chrono::Utc::now().timestamp() as u64;
        if current_time < position.end_time {
            return Err(crate::Error::Staking(crate::errors::StakingError::LockPeriodNotEnded));
        }
        
        // Calculate rewards
        let rewards = self.calculate_rewards(&position).await?;
        let total_return = position.amount + rewards;
        
        // Update position
        {
            let mut positions = self.staking_positions.write().await;
            if let Some(pos) = positions.get_mut(&staker) {
                pos.is_active = false;
                pos.rewards_claimed += rewards;
            }
        }
        
        // Update total staked
        {
            let mut total = self.total_staked.write().await;
            *total -= position.amount;
        }
        
        // Update total rewards
        {
            let mut total_rewards = self.total_rewards_distributed.write().await;
            *total_rewards += rewards;
        }
        
        tracing::info!("Unstaked {} tokens + {} rewards for address {}", position.amount, rewards, staker);
        Ok(total_return)
    }
    
    pub async fn claim_rewards(&self, staker: Address) -> crate::Result<u64> {
        let position = {
            let positions = self.staking_positions.read().await;
            positions.get(&staker).cloned()
        };
        
        let position = position.ok_or(crate::Error::Staking(crate::errors::StakingError::NoStakingPosition))?;
        
        if !position.is_active {
            return Err(crate::Error::Staking(crate::errors::StakingError::PositionNotActive));
        }
        
        let rewards = self.calculate_rewards(&position).await?;
        if rewards == 0 {
            return Err(crate::Error::Staking(crate::errors::StakingError::NoRewardsToClaim));
        }
        
        // Update claimed rewards
        {
            let mut positions = self.staking_positions.write().await;
            if let Some(pos) = positions.get_mut(&staker) {
                pos.rewards_claimed += rewards;
            }
        }
        
        // Update total rewards
        {
            let mut total_rewards = self.total_rewards_distributed.write().await;
            *total_rewards += rewards;
        }
        
        tracing::info!("Claimed {} rewards for address {}", rewards, staker);
        Ok(rewards)
    }
    
    pub async fn add_validator(&self, address: Address, stake_amount: u64) -> crate::Result<()> {
        let validator = Validator {
            address: address.clone(),
            stake_amount,
            commission_rate: (self.config.commission_rate * 100.0) as u32,
            total_delegated: 0,
            delegators: vec![],
            is_active: true,
            uptime: 1.0,
            last_block_produced: 0,
        };
        
        {
            let mut validators = self.validators.write().await;
            validators.insert(address, validator);
        }
        
        Ok(())
    }
    
    pub async fn delegate(&self, delegator: Address, validator: Address, amount: u64) -> crate::Result<()> {
        let mut validators = self.validators.write().await;
        
        if let Some(validator_info) = validators.get_mut(&validator) {
            if !validator_info.is_active {
                return Err(crate::Error::Staking(crate::errors::StakingError::PositionNotActive));
            }
            
            validator_info.total_delegated += amount;
            if !validator_info.delegators.contains(&delegator) {
                validator_info.delegators.push(delegator);
            }
        } else {
            return Err(crate::Error::NotFound);
        }
        
        Ok(())
    }
    
    pub async fn undelegate(&self, delegator: Address, validator: Address, amount: u64) -> crate::Result<()> {
        let mut validators = self.validators.write().await;
        
        if let Some(validator_info) = validators.get_mut(&validator) {
            if validator_info.total_delegated < amount {
                return Err(crate::Error::Staking(crate::errors::StakingError::InsufficientStakeAmount));
            }
            
            validator_info.total_delegated -= amount;
            
            // Remove delegator if no more delegation
            if validator_info.total_delegated == 0 {
                validator_info.delegators.retain(|&ref addr| addr != &delegator);
            }
        } else {
            return Err(crate::Error::NotFound);
        }
        
        Ok(())
    }
    
    async fn calculate_rewards(&self, position: &StakingPosition) -> crate::Result<u64> {
        let current_time = chrono::Utc::now().timestamp() as u64;
        let staking_duration = current_time - position.start_time;
        let staking_duration_years = staking_duration as f64 / (365.0 * 24.0 * 3600.0);
        
        let annual_reward_rate = self.config.reward_rate;
        let total_reward_rate = annual_reward_rate * staking_duration_years;
        
        let rewards = (position.amount as f64 * total_reward_rate) as u64;
        let claimed_rewards = position.rewards_claimed;
        
        if rewards > claimed_rewards {
            Ok(rewards - claimed_rewards)
        } else {
            Ok(0)
        }
    }
    
    pub async fn get_staking_position(&self, staker: &Address) -> Option<StakingPosition> {
        let positions = self.staking_positions.read().await;
        positions.get(staker).cloned()
    }
    
    pub async fn get_validator(&self, address: &Address) -> Option<Validator> {
        let validators = self.validators.read().await;
        validators.get(address).cloned()
    }
    
    pub async fn get_total_staked(&self) -> u64 {
        let total = self.total_staked.read().await;
        *total
    }
    
    pub async fn get_total_rewards_distributed(&self) -> u64 {
        let total = self.total_rewards_distributed.read().await;
        *total
    }
    
    pub async fn get_validator_count(&self) -> usize {
        let validators = self.validators.read().await;
        validators.len()
    }
    
    pub async fn get_active_validator_count(&self) -> usize {
        let validators = self.validators.read().await;
        validators.values().filter(|v| v.is_active).count()
    }
    
    pub async fn get_staking_positions_count(&self) -> usize {
        let positions = self.staking_positions.read().await;
        positions.len()
    }
} 