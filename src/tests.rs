#[cfg(test)]
mod tests {
    use crate::{
        Address, Config, BeaverNetwork, crypto::KeyPair,
        token::TokenManager, staking::StakingEngine,
        governance::GovernanceEngine, bridge::BridgeEngine,
    };

    #[test]
    fn test_address_creation() {
        let keypair = KeyPair::new();
        let address = keypair.get_address();
        assert_eq!(address.to_bytes().len(), 32);
    }

    #[test]
    fn test_token_manager() {
        let owner = Address::default();
        let mut token_manager = TokenManager::new(1_000_000_000, owner.clone());
        
        // Test initial balance
        assert_eq!(token_manager.get_balance(&owner), 1_000_000_000);
        
        // Test transfer
        let recipient = Address::from_string("0000000000000000000000000000000000000000000000000000000000000001").unwrap();
        let transfer_result = token_manager.transfer(owner.clone(), recipient.clone(), 1000);
        assert!(transfer_result.is_ok());
        
        // Test balances after transfer
        assert_eq!(token_manager.get_balance(&owner), 999_999_000);
        assert_eq!(token_manager.get_balance(&recipient), 1000);
    }

    #[test]
    fn test_config_validation() {
        let config = Config::default();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_staking_engine() {
        let config = crate::config::StakingConfig::default();
        let staking_engine = StakingEngine::new(config);
        
        // Test that staking engine can be created
        assert_eq!(staking_engine.config.min_stake_amount, 10_000);
    }

    #[test]
    fn test_governance_engine() {
        let config = crate::config::GovernanceConfig::default();
        let governance_engine = GovernanceEngine::new(config);
        
        // Test that governance engine can be created
        assert_eq!(governance_engine.config.min_proposal_voting_power, 100_000);
    }

    #[test]
    fn test_bridge_engine() {
        let config = crate::config::BridgeConfig::default();
        let bridge_engine = BridgeEngine::new(config);
        
        // Test that bridge engine can be created
        assert!(bridge_engine.config.enabled);
        assert_eq!(bridge_engine.config.min_signatures, 15);
    }

    #[tokio::test]
    async fn test_network_creation() {
        let config = Config::default();
        let network = BeaverNetwork::new(config);
        assert!(network.is_ok());
    }

    #[test]
    fn test_crypto_operations() {
        let keypair = KeyPair::new();
        let message = b"Hello, Beaver Network!";
        
        // Test signing
        let signature = keypair.sign(message);
        
        // Test verification
        assert!(keypair.verify(message, &signature));
        
        // Test invalid signature
        let invalid_signature = keypair.sign(b"Different message");
        assert!(!keypair.verify(message, &invalid_signature));
    }

    #[test]
    fn test_address_serialization() {
        let address = Address::from_string("0000000000000000000000000000000000000000000000000000000000000001").unwrap();
        let serialized = serde_json::to_string(&address).unwrap();
        let deserialized: Address = serde_json::from_str(&serialized).unwrap();
        assert_eq!(address, deserialized);
    }

    #[test]
    fn test_transaction_creation() {
        let from = Address::default();
        let to = Address::from_string("0000000000000000000000000000000000000000000000000000000000000001").unwrap();
        
        let transaction = crate::crypto::Transaction::new(
            from,
            to,
            1000,
            0,
            1000,
            21000,
        );
        
        assert_eq!(transaction.amount, 1000);
        assert_eq!(transaction.nonce, 0);
        assert_eq!(transaction.gas_price, 1000);
        assert_eq!(transaction.gas_limit, 21000);
    }
} 