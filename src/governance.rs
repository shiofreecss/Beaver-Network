use crate::{Address, config::GovernanceConfig};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tokio::sync::RwLock;
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GovernanceProposal {
    pub proposal_id: u64,
    pub proposer: Address,
    pub title: String,
    pub description: String,
    pub proposal_type: ProposalType,
    pub parameters: Vec<u8>,
    pub created_at: u64,
    pub voting_start: u64,
    pub voting_end: u64,
    pub executed: bool,
    pub votes_for: u64,
    pub votes_against: u64,
    pub votes_abstain: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ProposalType {
    ParameterChange,
    TokenMint,
    TokenBurn,
    ValidatorAddition,
    ValidatorRemoval,
    BridgeConfig,
    StakingConfig,
    GovernanceConfig,
    EmergencyPause,
    EmergencyUnpause,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum VoteType {
    For,
    Against,
    Abstain,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GovernanceVote {
    pub voter: Address,
    pub proposal_id: u64,
    pub vote: VoteType,
    pub voting_power: u64,
    pub timestamp: u64,
}

#[derive(Debug, Clone)]
pub struct GovernanceEngine {
    pub config: GovernanceConfig,
    pub proposals: Arc<RwLock<HashMap<u64, GovernanceProposal>>>,
    pub votes: Arc<RwLock<HashMap<(Address, u64), GovernanceVote>>>,
    pub next_proposal_id: Arc<RwLock<u64>>,
    pub total_voting_power: Arc<RwLock<u64>>,
}

impl GovernanceEngine {
    pub fn new(config: GovernanceConfig) -> Self {
        Self {
            config,
            proposals: Arc::new(RwLock::new(HashMap::new())),
            votes: Arc::new(RwLock::new(HashMap::new())),
            next_proposal_id: Arc::new(RwLock::new(1)),
            total_voting_power: Arc::new(RwLock::new(0)),
        }
    }
    
    pub async fn create_proposal(
        &self,
        proposer: Address,
        title: String,
        description: String,
        proposal_type: ProposalType,
        parameters: Vec<u8>,
    ) -> crate::Result<u64> {
        // Check if proposer has minimum voting power
        let voting_power = self.get_voting_power(&proposer).await;
        if voting_power < self.config.min_proposal_voting_power {
            return Err(crate::Error::Governance(crate::errors::GovernanceError::InsufficientVotingPower));
        }
        
        let proposal_id = {
            let mut id = self.next_proposal_id.write().await;
            let current_id = *id;
            *id += 1;
            current_id
        };
        
        let current_time = chrono::Utc::now().timestamp() as u64;
        
        let proposal = GovernanceProposal {
            proposal_id,
            proposer,
            title,
            description,
            proposal_type,
            parameters,
            created_at: current_time,
            voting_start: current_time + self.config.proposal_delay,
            voting_end: current_time + self.config.proposal_delay + self.config.voting_period,
            executed: false,
            votes_for: 0,
            votes_against: 0,
            votes_abstain: 0,
        };
        
        {
            let mut proposals = self.proposals.write().await;
            proposals.insert(proposal_id, proposal);
        }
        
        tracing::info!("Created governance proposal {}: {}", proposal_id, title);
        Ok(proposal_id)
    }
    
    pub async fn vote(
        &self,
        voter: Address,
        proposal_id: u64,
        vote: VoteType,
    ) -> crate::Result<()> {
        let proposal = {
            let proposals = self.proposals.read().await;
            proposals.get(&proposal_id).cloned()
        };
        
        let proposal = proposal.ok_or(crate::Error::Governance(crate::errors::GovernanceError::ProposalNotFound))?;
        
        let current_time = chrono::Utc::now().timestamp() as u64;
        if current_time < proposal.voting_start || current_time > proposal.voting_end {
            return Err(crate::Error::Governance(crate::errors::GovernanceError::VotingNotActive));
        }
        
        let voting_power = self.get_voting_power(&voter).await;
        if voting_power == 0 {
            return Err(crate::Error::Governance(crate::errors::GovernanceError::NoVotingPower));
        }
        
        // Check if already voted
        if self.has_voted(&voter, proposal_id).await {
            return Err(crate::Error::Governance(crate::errors::GovernanceError::AlreadyVoted));
        }
        
        let vote_record = GovernanceVote {
            voter: voter.clone(),
            proposal_id,
            vote: vote.clone(),
            voting_power,
            timestamp: current_time,
        };
        
        {
            let mut votes = self.votes.write().await;
            votes.insert((voter, proposal_id), vote_record);
        }
        
        // Update proposal vote counts
        {
            let mut proposals = self.proposals.write().await;
            if let Some(proposal) = proposals.get_mut(&proposal_id) {
                match vote {
                    VoteType::For => proposal.votes_for += voting_power,
                    VoteType::Against => proposal.votes_against += voting_power,
                    VoteType::Abstain => proposal.votes_abstain += voting_power,
                }
            }
        }
        
        tracing::info!("Vote cast on proposal {}: {:?} with {} voting power", proposal_id, vote, voting_power);
        Ok(())
    }
    
    pub async fn execute_proposal(&self, proposal_id: u64) -> crate::Result<()> {
        let proposal = {
            let mut proposals = self.proposals.write().await;
            proposals.get_mut(&proposal_id).cloned()
        };
        
        let proposal = proposal.ok_or(crate::Error::Governance(crate::errors::GovernanceError::ProposalNotFound))?;
        
        if proposal.executed {
            return Err(crate::Error::Governance(crate::errors::GovernanceError::ProposalAlreadyExecuted));
        }
        
        let current_time = chrono::Utc::now().timestamp() as u64;
        if current_time <= proposal.voting_end {
            return Err(crate::Error::Governance(crate::errors::GovernanceError::VotingStillActive));
        }
        
        let total_votes = proposal.votes_for + proposal.votes_against + proposal.votes_abstain;
        let quorum = self.get_total_voting_power().await * self.config.quorum_percentage as u64 / 100;
        
        if total_votes < quorum {
            return Err(crate::Error::Governance(crate::errors::GovernanceError::QuorumNotMet));
        }
        
        if proposal.votes_for <= proposal.votes_against {
            return Err(crate::Error::Governance(crate::errors::GovernanceError::ProposalRejected));
        }
        
        // Execute the proposal
        self.execute_proposal_actions(&proposal).await?;
        
        // Mark as executed
        {
            let mut proposals = self.proposals.write().await;
            if let Some(proposal) = proposals.get_mut(&proposal_id) {
                proposal.executed = true;
            }
        }
        
        tracing::info!("Proposal {} executed successfully", proposal_id);
        Ok(())
    }
    
    async fn execute_proposal_actions(&self, proposal: &GovernanceProposal) -> crate::Result<()> {
        match &proposal.proposal_type {
            ProposalType::ParameterChange => {
                // Execute parameter change
                tracing::info!("Executing parameter change proposal");
            },
            ProposalType::TokenMint => {
                // Execute token mint
                tracing::info!("Executing token mint proposal");
            },
            ProposalType::TokenBurn => {
                // Execute token burn
                tracing::info!("Executing token burn proposal");
            },
            ProposalType::ValidatorAddition => {
                // Execute validator addition
                tracing::info!("Executing validator addition proposal");
            },
            ProposalType::ValidatorRemoval => {
                // Execute validator removal
                tracing::info!("Executing validator removal proposal");
            },
            ProposalType::BridgeConfig => {
                // Execute bridge config change
                tracing::info!("Executing bridge config proposal");
            },
            ProposalType::StakingConfig => {
                // Execute staking config change
                tracing::info!("Executing staking config proposal");
            },
            ProposalType::GovernanceConfig => {
                // Execute governance config change
                tracing::info!("Executing governance config proposal");
            },
            ProposalType::EmergencyPause => {
                // Execute emergency pause
                tracing::info!("Executing emergency pause proposal");
            },
            ProposalType::EmergencyUnpause => {
                // Execute emergency unpause
                tracing::info!("Executing emergency unpause proposal");
            },
        }
        
        Ok(())
    }
    
    async fn get_voting_power(&self, address: &Address) -> u64 {
        // In a real implementation, this would calculate voting power based on token balance
        // For now, we'll return a fixed value
        1000
    }
    
    async fn get_total_voting_power(&self) -> u64 {
        let total = self.total_voting_power.read().await;
        *total
    }
    
    async fn has_voted(&self, voter: &Address, proposal_id: u64) -> bool {
        let votes = self.votes.read().await;
        votes.contains_key(&(voter.clone(), proposal_id))
    }
    
    pub async fn get_proposal(&self, proposal_id: u64) -> Option<GovernanceProposal> {
        let proposals = self.proposals.read().await;
        proposals.get(&proposal_id).cloned()
    }
    
    pub async fn get_active_proposals(&self) -> Vec<GovernanceProposal> {
        let current_time = chrono::Utc::now().timestamp() as u64;
        let proposals = self.proposals.read().await;
        
        proposals.values()
            .filter(|p| !p.executed && current_time >= p.voting_start && current_time <= p.voting_end)
            .cloned()
            .collect()
    }
    
    pub async fn get_pending_execution_proposals(&self) -> Vec<GovernanceProposal> {
        let current_time = chrono::Utc::now().timestamp() as u64;
        let proposals = self.proposals.read().await;
        
        proposals.values()
            .filter(|p| !p.executed && current_time > p.voting_end)
            .cloned()
            .collect()
    }
    
    pub async fn get_proposal_count(&self) -> u64 {
        let proposals = self.proposals.read().await;
        proposals.len() as u64
    }
    
    pub async fn get_vote_count(&self) -> u64 {
        let votes = self.votes.read().await;
        votes.len() as u64
    }
    
    pub async fn get_proposal_votes(&self, proposal_id: u64) -> Vec<GovernanceVote> {
        let votes = self.votes.read().await;
        
        votes.values()
            .filter(|v| v.proposal_id == proposal_id)
            .cloned()
            .collect()
    }
} 