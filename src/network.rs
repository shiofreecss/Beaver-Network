use crate::{Address, config::NetworkConfig, p2p::P2PNode};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tokio::sync::{RwLock, mpsc};
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Peer {
    pub address: String,
    pub node_id: String,
    pub version: String,
    pub last_seen: u64,
    pub is_connected: bool,
    pub latency: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NetworkMessage {
    Handshake {
        node_id: String,
        version: String,
        chain_id: String,
    },
    NewBlock {
        block_height: u64,
        block_hash: [u8; 32],
    },
    NewTransaction {
        transaction_hash: [u8; 32],
        sender: Address,
    },
    GetBlocks {
        start_height: u64,
        end_height: u64,
    },
    GetTransactions {
        transaction_hashes: Vec<[u8; 32]>,
    },
    BlockData {
        blocks: Vec<Vec<u8>>,
    },
    TransactionData {
        transactions: Vec<Vec<u8>>,
    },
    Ping,
    Pong,
}

#[derive(Debug)]
pub struct NetworkNode {
    pub config: NetworkConfig,
    pub node_id: String,
    pub peers: Arc<RwLock<HashMap<String, Peer>>>,
    pub is_running: Arc<RwLock<bool>>,
    p2p_node: Option<P2PNode>,
    message_sender: Option<mpsc::Sender<NetworkMessage>>,
}

impl NetworkNode {
    pub fn new(config: NetworkConfig) -> Self {
        let node_id = format!("beaver-node-{}", rand::random::<u64>());
        
        Self {
            config,
            node_id,
            peers: Arc::new(RwLock::new(HashMap::new())),
            is_running: Arc::new(RwLock::new(false)),
            p2p_node: None,
            message_sender: None,
        }
    }
    
    pub async fn start(&mut self) -> crate::Result<()> {
        tracing::info!("Starting network node {}", self.node_id);
        
        {
            let mut is_running = self.is_running.write().await;
            *is_running = true;
        }
        
        // Initialize P2P node
        let mut p2p_node = P2PNode::new(&self.config.listen_addr).await?;
        let message_sender = p2p_node.message_sender();
        
        // Start P2P node
        let p2p_handle = tokio::spawn(async move {
            if let Err(e) = p2p_node.start().await {
                tracing::error!("P2P node error: {}", e);
            }
        });
        
        self.message_sender = Some(message_sender);
        
        // Start peer maintenance
        let node = self.clone();
        tokio::spawn(async move {
            if let Err(e) = node.maintain_peers().await {
                tracing::error!("Peer maintenance error: {}", e);
            }
        });
        
        tracing::info!("Network node started successfully");
        Ok(())
    }
    
    pub async fn stop(&self) -> crate::Result<()> {
        tracing::info!("Stopping network node");
        
        {
            let mut is_running = self.is_running.write().await;
            *is_running = false;
        }
        
        tracing::info!("Network node stopped successfully");
        Ok(())
    }
    
    pub async fn discover_peers(&self) -> crate::Result<()> {
        tracing::info!("Starting peer discovery");
        
        // Add initial peers from config
        for peer_addr in &self.config.peers {
            self.add_peer(peer_addr.clone()).await?;
        }
        
        // In a real implementation, this would use libp2p for peer discovery
        // For now, we'll just simulate peer discovery
        loop {
            {
                let is_running = self.is_running.read().await;
                if !*is_running {
                    break;
                }
            }
            
            // Simulate discovering new peers
            if rand::random::<f64>() < 0.1 {
                let new_peer = format!("peer-{}", rand::random::<u64>());
                if let Err(e) = self.add_peer(new_peer).await {
                    tracing::debug!("Failed to add peer: {}", e);
                }
            }
            
            tokio::time::sleep(tokio::time::Duration::from_secs(30)).await;
        }
        
        Ok(())
    }
    
    pub async fn add_peer(&self, address: String) -> crate::Result<()> {
        let peer = Peer {
            address: address.clone(),
            node_id: format!("node-{}", rand::random::<u64>()),
            version: "1.0.0".to_string(),
            last_seen: chrono::Utc::now().timestamp() as u64,
            is_connected: false,
            latency: None,
        };
        
        {
            let mut peers = self.peers.write().await;
            if peers.len() < self.config.max_peers as usize {
                peers.insert(address, peer);
                tracing::debug!("Added peer: {}", address);
            }
        }
        
        Ok(())
    }
    
    pub async fn remove_peer(&self, address: &str) -> crate::Result<()> {
        {
            let mut peers = self.peers.write().await;
            peers.remove(address);
        }
        
        tracing::debug!("Removed peer: {}", address);
        Ok(())
    }
    
    pub async fn connect_to_peer(&self, address: &str) -> crate::Result<()> {
        // In a real implementation, this would establish a connection
        {
            let mut peers = self.peers.write().await;
            if let Some(peer) = peers.get_mut(address) {
                peer.is_connected = true;
                peer.last_seen = chrono::Utc::now().timestamp() as u64;
            }
        }
        
        tracing::debug!("Connected to peer: {}", address);
        Ok(())
    }
    
    pub async fn disconnect_from_peer(&self, address: &str) -> crate::Result<()> {
        {
            let mut peers = self.peers.write().await;
            if let Some(peer) = peers.get_mut(address) {
                peer.is_connected = false;
            }
        }
        
        tracing::debug!("Disconnected from peer: {}", address);
        Ok(())
    }
    
    pub async fn broadcast_message(&self, message: NetworkMessage) -> crate::Result<()> {
        if let Some(sender) = &self.message_sender {
            sender.send(message).await.map_err(|e| {
                crate::Error::NetworkError(format!("Failed to send message: {}", e))
            })?;
        }
        Ok(())
    }
    
    pub async fn send_message_to_peer(&self, address: &str, message: &NetworkMessage) -> crate::Result<()> {
        // In a real implementation, this would send the message over the network
        // For now, we'll just log it
        tracing::debug!("Sending message to {}: {:?}", address, message);
        Ok(())
    }
    
    pub async fn handle_messages(&self) -> crate::Result<()> {
        tracing::info!("Starting message handling");
        
        loop {
            {
                let is_running = self.is_running.read().await;
                if !*is_running {
                    break;
                }
            }
            
            // In a real implementation, this would receive messages from the network
            // For now, we'll just simulate message handling
            tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
        }
        
        Ok(())
    }
    
    pub async fn maintain_peers(&self) -> crate::Result<()> {
        tracing::info!("Starting peer maintenance");
        
        loop {
            {
                let is_running = self.is_running.read().await;
                if !*is_running {
                    break;
                }
            }
            
            let current_time = chrono::Utc::now().timestamp() as u64;
            let mut to_remove = Vec::new();
            
            {
                let mut peers = self.peers.write().await;
                for (address, peer) in peers.iter_mut() {
                    // Remove peers that haven't been seen for too long
                    if current_time - peer.last_seen > 300 { // 5 minutes
                        to_remove.push(address.clone());
                    }
                    
                    // Ping connected peers
                    if peer.is_connected {
                        if let Err(_) = self.ping_peer(address).await {
                            peer.is_connected = false;
                        }
                    }
                }
                
                // Remove inactive peers
                for address in to_remove {
                    peers.remove(&address);
                    tracing::debug!("Removed inactive peer: {}", address);
                }
            }
            
            tokio::time::sleep(tokio::time::Duration::from_secs(60)).await;
        }
        
        Ok(())
    }
    
    pub async fn ping_peer(&self, address: &str) -> crate::Result<()> {
        // In a real implementation, this would send a ping message
        // For now, we'll just simulate it
        let latency = rand::random::<u64>() % 100; // Random latency 0-99ms
        
        {
            let mut peers = self.peers.write().await;
            if let Some(peer) = peers.get_mut(address) {
                peer.latency = Some(latency);
                peer.last_seen = chrono::Utc::now().timestamp() as u64;
            }
        }
        
        Ok(())
    }
    
    pub async fn get_peer_count(&self) -> usize {
        let peers = self.peers.read().await;
        peers.len()
    }
    
    pub async fn get_connected_peer_count(&self) -> usize {
        let peers = self.peers.read().await;
        peers.values().filter(|p| p.is_connected).count()
    }
    
    pub async fn get_peers(&self) -> Vec<Peer> {
        let peers = self.peers.read().await;
        peers.values().cloned().collect()
    }
    
    pub fn get_node_id(&self) -> &str {
        &self.node_id
    }
    
    pub fn get_chain_id(&self) -> &str {
        &self.config.chain_id
    }
} 