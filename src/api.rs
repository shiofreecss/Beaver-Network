use crate::{Address, blockchain::BeaverNetwork};
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone)]
pub struct ApiServer {
    pub network: Arc<RwLock<BeaverNetwork>>,
    pub router: Router,
}

impl ApiServer {
    pub fn new(network: BeaverNetwork) -> Self {
        let network = Arc::new(RwLock::new(network));
        
        let router = Router::new()
            .route("/health", get(Self::health))
            .route("/metrics", get(Self::get_metrics))
            .route("/blocks/:height", get(Self::get_block))
            .route("/blocks/latest", get(Self::get_latest_block))
            .route("/transactions", post(Self::submit_transaction))
            .route("/transactions/:hash", get(Self::get_transaction))
            .route("/balance/:address", get(Self::get_balance))
            .route("/transfer", post(Self::transfer_tokens))
            .route("/staking/positions/:address", get(Self::get_staking_position))
            .route("/staking/stake", post(Self::stake))
            .route("/staking/unstake", post(Self::unstake))
            .route("/staking/claim-rewards", post(Self::claim_rewards))
            .route("/governance/proposals", get(Self::get_proposals))
            .route("/governance/proposals", post(Self::create_proposal))
            .route("/governance/proposals/:id/vote", post(Self::vote))
            .route("/bridge/transfers", get(Self::get_bridge_transfers))
            .route("/bridge/transfer", post(Self::initiate_bridge_transfer))
            .route("/validators", get(Self::get_validators))
            .route("/network/status", get(Self::get_network_status))
            .with_state(network.clone());
        
        Self { network, router }
    }
    
    pub async fn start(&self) -> crate::Result<()> {
        tracing::info!("Starting API server");
        
        let app = self.router.clone();
        let addr = "0.0.0.0:8080".parse().unwrap();
        
        tracing::info!("API server listening on {}", addr);
        
        axum::Server::bind(&addr)
            .serve(app.into_make_service())
            .await
            .map_err(|e| crate::Error::Api(format!("Failed to start API server: {}", e)))?;
        
        Ok(())
    }
    
    pub async fn stop(&self) -> crate::Result<()> {
        tracing::info!("Stopping API server");
        Ok(())
    }
    
    // Health check endpoint
    async fn health() -> Json<serde_json::Value> {
        Json(serde_json::json!({
            "status": "healthy",
            "timestamp": chrono::Utc::now().to_rfc3339()
        }))
    }
    
    // Get network metrics
    async fn get_metrics(State(network): State<Arc<RwLock<BeaverNetwork>>>) -> Json<serde_json::Value> {
        let network = network.read().await;
        let metrics = network.get_network_metrics().await;
        
        Json(serde_json::json!({
            "total_transactions": metrics.total_transactions,
            "active_validators": metrics.active_validators,
            "total_staked": metrics.total_staked,
            "average_block_time": metrics.average_block_time,
            "network_uptime": metrics.network_uptime,
            "bridge_transfers": metrics.bridge_transfers,
            "governance_proposals": metrics.governance_proposals
        }))
    }
    
    // Get block by height
    async fn get_block(
        State(network): State<Arc<RwLock<BeaverNetwork>>>,
        Path(height): Path<u64>,
    ) -> Result<Json<serde_json::Value>, StatusCode> {
        let network = network.read().await;
        let block = network.get_block(height).await;
        
        match block {
            Some(block) => Ok(Json(serde_json::json!({
                "height": block.header.height,
                "timestamp": block.header.timestamp,
                "proposer": block.header.proposer.to_string(),
                "transaction_count": block.transactions.len(),
                "validator_signatures": block.validator_signatures.len()
            }))),
            None => Err(StatusCode::NOT_FOUND),
        }
    }
    
    // Get latest block
    async fn get_latest_block(State(network): State<Arc<RwLock<BeaverNetwork>>>) -> Json<serde_json::Value> {
        let network = network.read().await;
        let block = network.get_latest_block().await;
        
        match block {
            Some(block) => Json(serde_json::json!({
                "height": block.header.height,
                "timestamp": block.header.timestamp,
                "proposer": block.header.proposer.to_string(),
                "transaction_count": block.transactions.len(),
                "validator_signatures": block.validator_signatures.len()
            })),
            None => Json(serde_json::json!({
                "height": 0,
                "timestamp": 0,
                "proposer": "",
                "transaction_count": 0,
                "validator_signatures": 0
            })),
        }
    }
    
    // Submit transaction
    async fn submit_transaction(
        State(network): State<Arc<RwLock<BeaverNetwork>>>,
        Json(payload): Json<SubmitTransactionRequest>,
    ) -> Result<Json<serde_json::Value>, StatusCode> {
        let network = network.read().await;
        
        // Create transaction
        let transaction = crate::crypto::Transaction::new(
            payload.from,
            payload.to,
            payload.amount,
            payload.nonce,
            payload.gas_price,
            payload.gas_limit,
        );
        
        match network.submit_transaction(transaction).await {
            Ok(hash) => Ok(Json(serde_json::json!({
                "success": true,
                "transaction_hash": hash.to_string()
            }))),
            Err(_) => Err(StatusCode::BAD_REQUEST),
        }
    }
    
    // Get transaction
    async fn get_transaction(
        State(network): State<Arc<RwLock<BeaverNetwork>>>,
        Path(hash): Path<String>,
    ) -> Result<Json<serde_json::Value>, StatusCode> {
        // In a real implementation, this would look up the transaction
        Ok(Json(serde_json::json!({
            "hash": hash,
            "status": "pending"
        })))
    }
    
    // Get balance
    async fn get_balance(
        State(network): State<Arc<RwLock<BeaverNetwork>>>,
        Path(address): Path<String>,
    ) -> Result<Json<serde_json::Value>, StatusCode> {
        let address = Address::from_string(&address)
            .map_err(|_| StatusCode::BAD_REQUEST)?;
        
        let network = network.read().await;
        let balance = network.get_balance(&address).await;
        
        Ok(Json(serde_json::json!({
            "address": address.to_string(),
            "balance": balance
        })))
    }
    
    // Transfer tokens
    async fn transfer_tokens(
        State(network): State<Arc<RwLock<BeaverNetwork>>>,
        Json(payload): Json<TransferRequest>,
    ) -> Result<Json<serde_json::Value>, StatusCode> {
        let network = network.read().await;
        
        match network.transfer_tokens(payload.from, payload.to, payload.amount).await {
            Ok(hash) => Ok(Json(serde_json::json!({
                "success": true,
                "transaction_hash": hash.to_string()
            }))),
            Err(_) => Err(StatusCode::BAD_REQUEST),
        }
    }
    
    // Get staking position
    async fn get_staking_position(
        State(network): State<Arc<RwLock<BeaverNetwork>>>,
        Path(address): Path<String>,
    ) -> Result<Json<serde_json::Value>, StatusCode> {
        let address = Address::from_string(&address)
            .map_err(|_| StatusCode::BAD_REQUEST)?;
        
        let network = network.read().await;
        let position = network.staking_engine.get_staking_position(&address).await;
        
        match position {
            Some(pos) => Ok(Json(serde_json::json!({
                "staker": pos.staker.to_string(),
                "amount": pos.amount,
                "lock_period": pos.lock_period,
                "start_time": pos.start_time,
                "end_time": pos.end_time,
                "rewards_claimed": pos.rewards_claimed,
                "is_active": pos.is_active
            }))),
            None => Err(StatusCode::NOT_FOUND),
        }
    }
    
    // Stake tokens
    async fn stake(
        State(network): State<Arc<RwLock<BeaverNetwork>>>,
        Json(payload): Json<StakeRequest>,
    ) -> Result<Json<serde_json::Value>, StatusCode> {
        let network = network.read().await;
        
        match network.staking_engine.stake(payload.staker, payload.amount, payload.lock_period).await {
            Ok(_) => Ok(Json(serde_json::json!({
                "success": true,
                "message": "Staking successful"
            }))),
            Err(_) => Err(StatusCode::BAD_REQUEST),
        }
    }
    
    // Unstake tokens
    async fn unstake(
        State(network): State<Arc<RwLock<BeaverNetwork>>>,
        Json(payload): Json<UnstakeRequest>,
    ) -> Result<Json<serde_json::Value>, StatusCode> {
        let network = network.read().await;
        
        match network.staking_engine.unstake(payload.staker).await {
            Ok(amount) => Ok(Json(serde_json::json!({
                "success": true,
                "amount_returned": amount
            }))),
            Err(_) => Err(StatusCode::BAD_REQUEST),
        }
    }
    
    // Claim rewards
    async fn claim_rewards(
        State(network): State<Arc<RwLock<BeaverNetwork>>>,
        Json(payload): Json<ClaimRewardsRequest>,
    ) -> Result<Json<serde_json::Value>, StatusCode> {
        let network = network.read().await;
        
        match network.staking_engine.claim_rewards(payload.staker).await {
            Ok(rewards) => Ok(Json(serde_json::json!({
                "success": true,
                "rewards_claimed": rewards
            }))),
            Err(_) => Err(StatusCode::BAD_REQUEST),
        }
    }
    
    // Get governance proposals
    async fn get_proposals(State(network): State<Arc<RwLock<BeaverNetwork>>>) -> Json<serde_json::Value> {
        let network = network.read().await;
        let proposals = network.governance_engine.get_active_proposals().await;
        
        let proposals_json: Vec<serde_json::Value> = proposals.iter().map(|p| {
            serde_json::json!({
                "id": p.proposal_id,
                "title": p.title,
                "description": p.description,
                "proposer": p.proposer.to_string(),
                "votes_for": p.votes_for,
                "votes_against": p.votes_against,
                "votes_abstain": p.votes_abstain,
                "voting_start": p.voting_start,
                "voting_end": p.voting_end,
                "executed": p.executed
            })
        }).collect();
        
        Json(serde_json::json!({
            "proposals": proposals_json
        }))
    }
    
    // Create governance proposal
    async fn create_proposal(
        State(network): State<Arc<RwLock<BeaverNetwork>>>,
        Json(payload): Json<CreateProposalRequest>,
    ) -> Result<Json<serde_json::Value>, StatusCode> {
        let network = network.read().await;
        
        match network.governance_engine.create_proposal(
            payload.proposer,
            payload.title,
            payload.description,
            payload.proposal_type,
            payload.parameters,
        ).await {
            Ok(proposal_id) => Ok(Json(serde_json::json!({
                "success": true,
                "proposal_id": proposal_id
            }))),
            Err(_) => Err(StatusCode::BAD_REQUEST),
        }
    }
    
    // Vote on proposal
    async fn vote(
        State(network): State<Arc<RwLock<BeaverNetwork>>>,
        Path(proposal_id): Path<u64>,
        Json(payload): Json<VoteRequest>,
    ) -> Result<Json<serde_json::Value>, StatusCode> {
        let network = network.read().await;
        
        match network.governance_engine.vote(payload.voter, proposal_id, payload.vote).await {
            Ok(_) => Ok(Json(serde_json::json!({
                "success": true,
                "message": "Vote recorded"
            }))),
            Err(_) => Err(StatusCode::BAD_REQUEST),
        }
    }
    
    // Get bridge transfers
    async fn get_bridge_transfers(State(network): State<Arc<RwLock<BeaverNetwork>>>) -> Json<serde_json::Value> {
        let network = network.read().await;
        let transfers = network.bridge_engine.get_pending_transfers().await;
        
        let transfers_json: Vec<serde_json::Value> = transfers.iter().map(|t| {
            serde_json::json!({
                "transfer_id": hex::encode(t.transfer_id),
                "source_chain": t.source_chain,
                "target_chain": t.target_chain,
                "sender": t.sender.to_string(),
                "recipient": t.recipient.to_string(),
                "amount": t.amount,
                "status": format!("{:?}", t.status),
                "created_at": t.created_at
            })
        }).collect();
        
        Json(serde_json::json!({
            "transfers": transfers_json
        }))
    }
    
    // Initiate bridge transfer
    async fn initiate_bridge_transfer(
        State(network): State<Arc<RwLock<BeaverNetwork>>>,
        Json(payload): Json<BridgeTransferRequest>,
    ) -> Result<Json<serde_json::Value>, StatusCode> {
        let network = network.read().await;
        
        match network.bridge_engine.initiate_transfer(
            payload.source_chain,
            payload.target_chain,
            payload.sender,
            payload.recipient,
            payload.amount,
        ).await {
            Ok(transfer_id) => Ok(Json(serde_json::json!({
                "success": true,
                "transfer_id": hex::encode(transfer_id)
            }))),
            Err(_) => Err(StatusCode::BAD_REQUEST),
        }
    }
    
    // Get validators
    async fn get_validators(State(network): State<Arc<RwLock<BeaverNetwork>>>) -> Json<serde_json::Value> {
        let network = network.read().await;
        let validators = network.consensus.get_active_validators();
        
        let validators_json: Vec<serde_json::Value> = validators.iter().map(|v| {
            serde_json::json!({
                "address": v.address.to_string(),
                "stake_amount": v.stake_amount,
                "commission_rate": v.commission_rate,
                "total_delegated": v.total_delegated,
                "uptime": v.uptime,
                "last_block_produced": v.last_block_produced,
                "reputation_score": v.reputation_score
            })
        }).collect();
        
        Json(serde_json::json!({
            "validators": validators_json
        }))
    }
    
    // Get network status
    async fn get_network_status(State(network): State<Arc<RwLock<BeaverNetwork>>>) -> Json<serde_json::Value> {
        let network = network.read().await;
        let block_count = network.get_block_count().await;
        let mempool_size = network.get_mempool_size().await;
        let peer_count = network.network_node.get_peer_count().await;
        let connected_peer_count = network.network_node.get_connected_peer_count().await;
        
        Json(serde_json::json!({
            "block_count": block_count,
            "mempool_size": mempool_size,
            "peer_count": peer_count,
            "connected_peer_count": connected_peer_count,
            "chain_id": network.config.network.chain_id,
            "node_id": network.network_node.get_node_id()
        }))
    }
}

// Request/Response types
#[derive(Debug, Deserialize)]
pub struct SubmitTransactionRequest {
    pub from: Address,
    pub to: Address,
    pub amount: u64,
    pub nonce: u64,
    pub gas_price: u64,
    pub gas_limit: u64,
}

#[derive(Debug, Deserialize)]
pub struct TransferRequest {
    pub from: Address,
    pub to: Address,
    pub amount: u64,
}

#[derive(Debug, Deserialize)]
pub struct StakeRequest {
    pub staker: Address,
    pub amount: u64,
    pub lock_period: u64,
}

#[derive(Debug, Deserialize)]
pub struct UnstakeRequest {
    pub staker: Address,
}

#[derive(Debug, Deserialize)]
pub struct ClaimRewardsRequest {
    pub staker: Address,
}

#[derive(Debug, Deserialize)]
pub struct CreateProposalRequest {
    pub proposer: Address,
    pub title: String,
    pub description: String,
    pub proposal_type: crate::governance::ProposalType,
    pub parameters: Vec<u8>,
}

#[derive(Debug, Deserialize)]
pub struct VoteRequest {
    pub voter: Address,
    pub vote: crate::governance::VoteType,
}

#[derive(Debug, Deserialize)]
pub struct BridgeTransferRequest {
    pub source_chain: String,
    pub target_chain: String,
    pub sender: Address,
    pub recipient: Address,
    pub amount: u64,
} 