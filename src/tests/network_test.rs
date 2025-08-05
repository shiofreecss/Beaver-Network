use crate::{
    network::{NetworkNode, NetworkMessage},
    config::NetworkConfig,
};
use tokio::time::Duration;

#[tokio::test]
async fn test_network_node() {
    // Create test configuration
    let config = NetworkConfig {
        chain_id: "test-chain".to_string(),
        listen_addr: "127.0.0.1:0".to_string(), // Random port
        peers: vec![],
        max_peers: 10,
        block_time: 1,
        max_block_size: 1024,
        validator_count: 4,
        backup_validator_count: 10,
    };

    // Create and start first node
    let mut node1 = NetworkNode::new(config.clone());
    node1.start().await.expect("Failed to start node 1");

    // Create and start second node
    let mut node2 = NetworkNode::new(config.clone());
    node2.start().await.expect("Failed to start node 2");

    // Wait for nodes to establish connection
    tokio::time::sleep(Duration::from_secs(2)).await;

    // Test message broadcast
    let test_message = NetworkMessage::Ping;
    node1.broadcast_message(test_message.clone()).await.expect("Failed to broadcast message");

    // Wait for message propagation
    tokio::time::sleep(Duration::from_secs(1)).await;

    // Cleanup
    node1.stop().await.expect("Failed to stop node 1");
    node2.stop().await.expect("Failed to stop node 2");
}