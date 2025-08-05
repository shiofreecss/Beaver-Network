use ed25519_dalek::{Keypair, PublicKey, SecretKey, Signature, Verifier};
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Address([u8; 32]);

impl Address {
    pub fn new(public_key: &PublicKey) -> Self {
        let mut hasher = Sha256::new();
        hasher.update(public_key.as_bytes());
        let result = hasher.finalize();
        let mut address = [0u8; 32];
        address.copy_from_slice(&result);
        Address(address)
    }
    
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Address(bytes)
    }
    
    pub fn to_bytes(&self) -> [u8; 32] {
        self.0
    }
    
    pub fn to_string(&self) -> String {
        hex::encode(self.0)
    }
    
    pub fn from_string(s: &str) -> crate::Result<Self> {
        let bytes = hex::decode(s)
            .map_err(|e| crate::Error::InvalidAddress(format!("Invalid hex string: {}", e)))?;
        
        if bytes.len() != 32 {
            return Err(crate::Error::InvalidAddress("Address must be 32 bytes".to_string()));
        }
        
        let mut address = [0u8; 32];
        address.copy_from_slice(&bytes);
        Ok(Address(address))
    }
}

impl Default for Address {
    fn default() -> Self {
        Address([0u8; 32])
    }
}

impl std::fmt::Display for Address {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_string())
    }
}

#[derive(Debug, Clone)]
pub struct KeyPair {
    pub keypair: Keypair,
    pub address: Address,
}

impl KeyPair {
    pub fn new() -> Self {
        let keypair = Keypair::generate(&mut OsRng);
        let address = Address::new(&keypair.public);
        Self { keypair, address }
    }
    
    pub fn from_secret_key(secret_key: SecretKey) -> Self {
        let public_key = PublicKey::from(&secret_key);
        let keypair = Keypair {
            secret: secret_key,
            public: public_key,
        };
        let address = Address::new(&public_key);
        Self { keypair, address }
    }
    
    pub fn sign(&self, message: &[u8]) -> Signature {
        self.keypair.sign(message)
    }
    
    pub fn verify(&self, message: &[u8], signature: &Signature) -> bool {
        self.keypair.public.verify(message, signature).is_ok()
    }
    
    pub fn get_address(&self) -> Address {
        self.address.clone()
    }
    
    pub fn get_public_key(&self) -> PublicKey {
        self.keypair.public
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionHash([u8; 32]);

impl TransactionHash {
    pub fn new(data: &[u8]) -> Self {
        let mut hasher = Sha256::new();
        hasher.update(data);
        let result = hasher.finalize();
        let mut hash = [0u8; 32];
        hash.copy_from_slice(&result);
        TransactionHash(hash)
    }
    
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        TransactionHash(bytes)
    }
    
    pub fn to_bytes(&self) -> [u8; 32] {
        self.0
    }
    
    pub fn to_string(&self) -> String {
        hex::encode(self.0)
    }
}

impl std::fmt::Display for TransactionHash {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_string())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub hash: TransactionHash,
    pub from: Address,
    pub to: Address,
    pub amount: u64,
    pub nonce: u64,
    pub signature: Option<Signature>,
    pub timestamp: u64,
    pub gas_price: u64,
    pub gas_limit: u64,
}

impl Transaction {
    pub fn new(
        from: Address,
        to: Address,
        amount: u64,
        nonce: u64,
        gas_price: u64,
        gas_limit: u64,
    ) -> Self {
        let timestamp = chrono::Utc::now().timestamp() as u64;
        let mut tx = Self {
            hash: TransactionHash::new(&[]), // Will be set after signing
            from,
            to,
            amount,
            nonce,
            signature: None,
            timestamp,
            gas_price,
            gas_limit,
        };
        
        tx.hash = Self::calculate_hash(&tx);
        tx
    }
    
    pub fn sign(&mut self, keypair: &KeyPair) -> crate::Result<()> {
        if keypair.get_address() != self.from {
            return Err(crate::Error::Unauthorized);
        }
        
        let message = self.to_bytes_for_signing();
        let signature = keypair.sign(&message);
        self.signature = Some(signature);
        
        Ok(())
    }
    
    pub fn verify(&self) -> crate::Result<bool> {
        let signature = self.signature.as_ref()
            .ok_or(crate::Error::Validation("Transaction not signed".to_string()))?;
        
        let message = self.to_bytes_for_signing();
        let public_key = PublicKey::from_bytes(&self.from.to_bytes())
            .map_err(|e| crate::Error::Crypto(format!("Invalid public key: {}", e)))?;
        
        Ok(public_key.verify(&message, signature).is_ok())
    }
    
    pub fn to_bytes_for_signing(&self) -> Vec<u8> {
        let mut data = Vec::new();
        data.extend_from_slice(&self.from.to_bytes());
        data.extend_from_slice(&self.to.to_bytes());
        data.extend_from_slice(&self.amount.to_le_bytes());
        data.extend_from_slice(&self.nonce.to_le_bytes());
        data.extend_from_slice(&self.timestamp.to_le_bytes());
        data.extend_from_slice(&self.gas_price.to_le_bytes());
        data.extend_from_slice(&self.gas_limit.to_le_bytes());
        data
    }
    
    pub fn calculate_hash(tx: &Transaction) -> TransactionHash {
        let mut data = Vec::new();
        data.extend_from_slice(&tx.from.to_bytes());
        data.extend_from_slice(&tx.to.to_bytes());
        data.extend_from_slice(&tx.amount.to_le_bytes());
        data.extend_from_slice(&tx.nonce.to_le_bytes());
        data.extend_from_slice(&tx.timestamp.to_le_bytes());
        data.extend_from_slice(&tx.gas_price.to_le_bytes());
        data.extend_from_slice(&tx.gas_limit.to_le_bytes());
        
        if let Some(signature) = &tx.signature {
            data.extend_from_slice(signature.to_bytes().as_slice());
        }
        
        TransactionHash::new(&data)
    }
}

#[derive(Debug, Clone)]
pub struct CryptoManager {
    keypairs: HashMap<Address, KeyPair>,
}

impl CryptoManager {
    pub fn new() -> Self {
        Self {
            keypairs: HashMap::new(),
        }
    }
    
    pub fn generate_keypair(&mut self) -> Address {
        let keypair = KeyPair::new();
        let address = keypair.get_address();
        self.keypairs.insert(address.clone(), keypair);
        address
    }
    
    pub fn add_keypair(&mut self, keypair: KeyPair) {
        let address = keypair.get_address();
        self.keypairs.insert(address, keypair);
    }
    
    pub fn get_keypair(&self, address: &Address) -> Option<&KeyPair> {
        self.keypairs.get(address)
    }
    
    pub fn sign_transaction(&self, tx: &mut Transaction) -> crate::Result<()> {
        let keypair = self.get_keypair(&tx.from)
            .ok_or(crate::Error::NotFound)?;
        
        tx.sign(keypair)
    }
    
    pub fn verify_transaction(&self, tx: &Transaction) -> crate::Result<bool> {
        tx.verify()
    }
}

pub fn hash_data(data: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let result = hasher.finalize();
    let mut hash = [0u8; 32];
    hash.copy_from_slice(&result);
    hash
}

pub fn verify_signature(message: &[u8], signature: &Signature, public_key: &PublicKey) -> bool {
    public_key.verify(message, signature).is_ok()
} 