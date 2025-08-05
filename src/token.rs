use crate::{Address, crypto::TransactionHash};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub use crate::crypto::Address;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BeaverToken {
    pub total_supply: u64,
    pub circulating_supply: u64,
    pub balances: HashMap<Address, u64>,
    pub allowances: HashMap<(Address, Address), u64>,
    pub owner: Address,
    pub paused: bool,
    pub name: String,
    pub symbol: String,
    pub decimals: u8,
}

impl BeaverToken {
    pub fn new(initial_supply: u64, owner: Address) -> Self {
        let mut balances = HashMap::new();
        balances.insert(owner.clone(), initial_supply);
        
        Self {
            total_supply: initial_supply,
            circulating_supply: initial_supply,
            balances,
            allowances: HashMap::new(),
            owner,
            paused: false,
            name: "Beaver Token".to_string(),
            symbol: "BEAVER".to_string(),
            decimals: 18,
        }
    }
    
    pub fn transfer(&mut self, from: Address, to: Address, amount: u64) -> crate::Result<()> {
        if self.paused {
            return Err(crate::Error::Token(crate::errors::TokenError::TokenPaused));
        }
        
        if amount == 0 {
            return Err(crate::Error::Token(crate::errors::TokenError::InvalidAmount));
        }
        
        let from_balance = self.balances.get(&from).unwrap_or(&0);
        if *from_balance < amount {
            return Err(crate::Error::InsufficientBalance {
                required: amount,
                available: *from_balance,
            });
        }
        
        let to_balance = self.balances.get(&to).unwrap_or(&0);
        
        self.balances.insert(from, from_balance - amount);
        self.balances.insert(to, to_balance + amount);
        
        Ok(())
    }
    
    pub fn approve(&mut self, owner: Address, spender: Address, amount: u64) -> crate::Result<()> {
        if self.paused {
            return Err(crate::Error::Token(crate::errors::TokenError::TokenPaused));
        }
        
        self.allowances.insert((owner, spender), amount);
        Ok(())
    }
    
    pub fn transfer_from(
        &mut self,
        spender: Address,
        from: Address,
        to: Address,
        amount: u64,
    ) -> crate::Result<()> {
        if self.paused {
            return Err(crate::Error::Token(crate::errors::TokenError::TokenPaused));
        }
        
        let allowance = self.allowances.get(&(from.clone(), spender.clone())).unwrap_or(&0);
        if *allowance < amount {
            return Err(crate::Error::Token(crate::errors::TokenError::InsufficientAllowance));
        }
        
        self.transfer(from.clone(), to, amount)?;
        
        self.allowances.insert((from, spender), allowance - amount);
        Ok(())
    }
    
    pub fn mint(&mut self, to: Address, amount: u64) -> crate::Result<()> {
        if self.paused {
            return Err(crate::Error::Token(crate::errors::TokenError::TokenPaused));
        }
        
        if amount == 0 {
            return Err(crate::Error::Token(crate::errors::TokenError::InvalidAmount));
        }
        
        let current_balance = self.balances.get(&to).unwrap_or(&0);
        self.balances.insert(to, current_balance + amount);
        self.total_supply += amount;
        self.circulating_supply += amount;
        
        Ok(())
    }
    
    pub fn burn(&mut self, from: Address, amount: u64) -> crate::Result<()> {
        if self.paused {
            return Err(crate::Error::Token(crate::errors::TokenError::TokenPaused));
        }
        
        if amount == 0 {
            return Err(crate::Error::Token(crate::errors::TokenError::InvalidAmount));
        }
        
        let current_balance = self.balances.get(&from).unwrap_or(&0);
        if *current_balance < amount {
            return Err(crate::Error::InsufficientBalance {
                required: amount,
                available: *current_balance,
            });
        }
        
        self.balances.insert(from, current_balance - amount);
        self.circulating_supply -= amount;
        
        Ok(())
    }
    
    pub fn get_balance(&self, address: &Address) -> u64 {
        *self.balances.get(address).unwrap_or(&0)
    }
    
    pub fn get_allowance(&self, owner: &Address, spender: &Address) -> u64 {
        *self.allowances.get(&(owner.clone(), spender.clone())).unwrap_or(&0)
    }
    
    pub fn pause(&mut self, caller: Address) -> crate::Result<()> {
        if caller != self.owner {
            return Err(crate::Error::Unauthorized);
        }
        
        self.paused = true;
        Ok(())
    }
    
    pub fn unpause(&mut self, caller: Address) -> crate::Result<()> {
        if caller != self.owner {
            return Err(crate::Error::Unauthorized);
        }
        
        self.paused = false;
        Ok(())
    }
    
    pub fn is_paused(&self) -> bool {
        self.paused
    }
    
    pub fn get_total_supply(&self) -> u64 {
        self.total_supply
    }
    
    pub fn get_circulating_supply(&self) -> u64 {
        self.circulating_supply
    }
    
    pub fn get_name(&self) -> &str {
        &self.name
    }
    
    pub fn get_symbol(&self) -> &str {
        &self.symbol
    }
    
    pub fn get_decimals(&self) -> u8 {
        self.decimals
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenTransaction {
    pub hash: TransactionHash,
    pub from: Address,
    pub to: Address,
    pub amount: u64,
    pub transaction_type: TokenTransactionType,
    pub timestamp: u64,
    pub block_height: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TokenTransactionType {
    Transfer,
    Mint,
    Burn,
    Approve,
    TransferFrom,
}

#[derive(Debug, Clone)]
pub struct TokenManager {
    pub token: BeaverToken,
    pub transactions: HashMap<TransactionHash, TokenTransaction>,
    pub nonces: HashMap<Address, u64>,
}

impl TokenManager {
    pub fn new(initial_supply: u64, owner: Address) -> Self {
        Self {
            token: BeaverToken::new(initial_supply, owner),
            transactions: HashMap::new(),
            nonces: HashMap::new(),
        }
    }
    
    pub fn transfer(&mut self, from: Address, to: Address, amount: u64) -> crate::Result<TransactionHash> {
        self.token.transfer(from.clone(), to.clone(), amount)?;
        
        let nonce = self.get_nonce(&from);
        let tx = TokenTransaction {
            hash: TransactionHash::new(&[]), // Will be set properly
            from,
            to,
            amount,
            transaction_type: TokenTransactionType::Transfer,
            timestamp: chrono::Utc::now().timestamp() as u64,
            block_height: 0, // Will be set by blockchain
        };
        
        let hash = self.calculate_transaction_hash(&tx);
        let mut tx = tx;
        tx.hash = hash;
        
        self.transactions.insert(hash.clone(), tx);
        self.increment_nonce(&from);
        
        Ok(hash)
    }
    
    pub fn mint(&mut self, to: Address, amount: u64) -> crate::Result<TransactionHash> {
        self.token.mint(to.clone(), amount)?;
        
        let tx = TokenTransaction {
            hash: TransactionHash::new(&[]),
            from: Address::default(), // Mint from zero address
            to,
            amount,
            transaction_type: TokenTransactionType::Mint,
            timestamp: chrono::Utc::now().timestamp() as u64,
            block_height: 0,
        };
        
        let hash = self.calculate_transaction_hash(&tx);
        let mut tx = tx;
        tx.hash = hash;
        
        self.transactions.insert(hash.clone(), tx);
        
        Ok(hash)
    }
    
    pub fn burn(&mut self, from: Address, amount: u64) -> crate::Result<TransactionHash> {
        self.token.burn(from.clone(), amount)?;
        
        let nonce = self.get_nonce(&from);
        let tx = TokenTransaction {
            hash: TransactionHash::new(&[]),
            from,
            to: Address::default(), // Burn to zero address
            amount,
            transaction_type: TokenTransactionType::Burn,
            timestamp: chrono::Utc::now().timestamp() as u64,
            block_height: 0,
        };
        
        let hash = self.calculate_transaction_hash(&tx);
        let mut tx = tx;
        tx.hash = hash;
        
        self.transactions.insert(hash.clone(), tx);
        self.increment_nonce(&from);
        
        Ok(hash)
    }
    
    pub fn approve(&mut self, owner: Address, spender: Address, amount: u64) -> crate::Result<TransactionHash> {
        self.token.approve(owner.clone(), spender.clone(), amount)?;
        
        let nonce = self.get_nonce(&owner);
        let tx = TokenTransaction {
            hash: TransactionHash::new(&[]),
            from: owner,
            to: spender,
            amount,
            transaction_type: TokenTransactionType::Approve,
            timestamp: chrono::Utc::now().timestamp() as u64,
            block_height: 0,
        };
        
        let hash = self.calculate_transaction_hash(&tx);
        let mut tx = tx;
        tx.hash = hash;
        
        self.transactions.insert(hash.clone(), tx);
        self.increment_nonce(&owner);
        
        Ok(hash)
    }
    
    pub fn transfer_from(&mut self, spender: Address, from: Address, to: Address, amount: u64) -> crate::Result<TransactionHash> {
        self.token.transfer_from(spender.clone(), from.clone(), to.clone(), amount)?;
        
        let nonce = self.get_nonce(&spender);
        let tx = TokenTransaction {
            hash: TransactionHash::new(&[]),
            from: spender,
            to,
            amount,
            transaction_type: TokenTransactionType::TransferFrom,
            timestamp: chrono::Utc::now().timestamp() as u64,
            block_height: 0,
        };
        
        let hash = self.calculate_transaction_hash(&tx);
        let mut tx = tx;
        tx.hash = hash;
        
        self.transactions.insert(hash.clone(), tx);
        self.increment_nonce(&spender);
        
        Ok(hash)
    }
    
    pub fn get_balance(&self, address: &Address) -> u64 {
        self.token.get_balance(address)
    }
    
    pub fn get_allowance(&self, owner: &Address, spender: &Address) -> u64 {
        self.token.get_allowance(owner, spender)
    }
    
    pub fn get_transaction(&self, hash: &TransactionHash) -> Option<&TokenTransaction> {
        self.transactions.get(hash)
    }
    
    pub fn get_nonce(&self, address: &Address) -> u64 {
        *self.nonces.get(address).unwrap_or(&0)
    }
    
    fn increment_nonce(&mut self, address: &Address) {
        let nonce = self.get_nonce(address);
        self.nonces.insert(address.clone(), nonce + 1);
    }
    
    fn calculate_transaction_hash(&self, tx: &TokenTransaction) -> TransactionHash {
        let mut data = Vec::new();
        data.extend_from_slice(&tx.from.to_bytes());
        data.extend_from_slice(&tx.to.to_bytes());
        data.extend_from_slice(&tx.amount.to_le_bytes());
        data.extend_from_slice(&tx.timestamp.to_le_bytes());
        
        match &tx.transaction_type {
            TokenTransactionType::Transfer => data.push(0),
            TokenTransactionType::Mint => data.push(1),
            TokenTransactionType::Burn => data.push(2),
            TokenTransactionType::Approve => data.push(3),
            TokenTransactionType::TransferFrom => data.push(4),
        }
        
        TransactionHash::new(&data)
    }
} 